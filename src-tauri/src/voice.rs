//! "Hey Anton" voice commands. Off until you turn it on. Uses Windows' own
//! offline speech recognition with a fixed list of phrases, so audio never
//! leaves the PC and Anton only reacts to the phrases below.

use crate::Event;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

static WANTED: AtomicBool = AtomicBool::new(false);
static LISTENING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    FocusStart,
    FocusStop,
    OpenKeeper,
    Weather,
    Meetings,
    Notifications,
    Sleep,
    Wake,
    Dance,
    ComeHere,
    Screenshot,
    Summary,
    Stats,
}

/// Every phrase Anton listens for, and what it does.
pub const PHRASES: &[(&str, Command)] = &[
    ("hey anton start a timer", Command::FocusStart),
    ("hey anton start focus", Command::FocusStart),
    ("hey anton stop the timer", Command::FocusStop),
    ("hey anton open the keeper", Command::OpenKeeper),
    ("hey anton open keeper", Command::OpenKeeper),
    ("hey anton what's the weather", Command::Weather),
    ("hey anton how's the weather", Command::Weather),
    ("hey anton what are my next meetings", Command::Meetings),
    ("hey anton what's my next meeting", Command::Meetings),
    (
        "hey anton what notifications do i have",
        Command::Notifications,
    ),
    ("hey anton any notifications", Command::Notifications),
    ("hey anton go to sleep", Command::Sleep),
    ("hey anton wake up", Command::Wake),
    ("hey anton dance", Command::Dance),
    ("hey anton come here", Command::ComeHere),
    ("hey anton take a screenshot", Command::Screenshot),
    ("hey anton how was my day", Command::Summary),
    ("hey anton how's my computer", Command::Stats),
];

pub fn set_enabled(on: bool) {
    WANTED.store(on, Ordering::Relaxed);
}

/// True while the microphone is actually being listened to.
pub fn listening() -> bool {
    LISTENING.load(Ordering::Relaxed)
}

pub fn command_for(text: &str) -> Option<Command> {
    let t = text.to_lowercase().replace('\u{2019}', "'");
    PHRASES
        .iter()
        .find(|(p, _)| *p == t.trim())
        .map(|(_, c)| *c)
}

#[cfg(windows)]
pub fn start(tx: Sender<Event>, error: Arc<Mutex<String>>) {
    use windows::core::HSTRING;
    use windows::Foundation::TypedEventHandler;
    use windows::Media::SpeechRecognition::{
        SpeechContinuousRecognitionResultGeneratedEventArgs, SpeechContinuousRecognitionSession,
        SpeechRecognitionConfidence, SpeechRecognitionListConstraint,
        SpeechRecognitionResultStatus, SpeechRecognizer,
    };
    use windows_collections::IIterable;

    fn open(
        tx: Sender<Event>,
    ) -> windows::core::Result<(SpeechRecognizer, SpeechContinuousRecognitionSession)> {
        let recognizer = SpeechRecognizer::new()?;
        let phrases: Vec<HSTRING> = PHRASES.iter().map(|(p, _)| HSTRING::from(*p)).collect();
        let list: IIterable<HSTRING> = phrases.into();
        let constraint = SpeechRecognitionListConstraint::Create(&list)?;
        recognizer.Constraints()?.Append(&constraint)?;
        let compiled = recognizer.CompileConstraintsAsync()?.get()?;
        if compiled.Status()? != SpeechRecognitionResultStatus::Success {
            return Err(windows::core::Error::new(
                windows::core::HRESULT(-1),
                "speech set-up failed",
            ));
        }
        let session = recognizer.ContinuousRecognitionSession()?;
        session.ResultGenerated(&TypedEventHandler::<
            SpeechContinuousRecognitionSession,
            SpeechContinuousRecognitionResultGeneratedEventArgs,
        >::new(move |_, args| {
            if let Some(args) = args.as_ref() {
                let result = args.Result()?;
                let confident = matches!(
                    result.Confidence()?,
                    SpeechRecognitionConfidence::High | SpeechRecognitionConfidence::Medium
                );
                if confident {
                    if let Some(cmd) = command_for(&result.Text()?.to_string()) {
                        let _ = tx.send(Event::Voice(cmd));
                    }
                }
            }
            Ok(())
        }))?;
        session.StartAsync()?.get()?;
        Ok((recognizer, session))
    }

    std::thread::spawn(move || {
        // SAFETY: WinRT needs the thread joined to an apartment first.
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            );
        }
        let mut live: Option<(SpeechRecognizer, SpeechContinuousRecognitionSession)> = None;
        let mut failed_once = false;
        loop {
            let wanted = WANTED.load(Ordering::Relaxed);
            if wanted && live.is_none() && !failed_once {
                match open(tx.clone()) {
                    Ok(pair) => {
                        live = Some(pair);
                        LISTENING.store(true, Ordering::Relaxed);
                        *error.lock().unwrap() = String::new();
                    }
                    Err(e) => {
                        failed_once = true;
                        *error.lock().unwrap() = format!(
                            "Windows speech recognition couldn't start ({}). Check Settings > Privacy & security > Microphone, and that an English speech language is installed.",
                            e.message()
                        );
                    }
                }
            } else if !wanted {
                failed_once = false;
                if let Some((_, session)) = live.take() {
                    let _ = session.StopAsync().and_then(|a| a.get());
                }
                LISTENING.store(false, Ordering::Relaxed);
            }
            std::thread::sleep(std::time::Duration::from_millis(800));
        }
    });
}

#[cfg(not(windows))]
pub fn start(_tx: Sender<Event>, error: Arc<Mutex<String>>) {
    *error.lock().unwrap() = "Voice commands need Windows".into();
}

#[cfg(test)]
mod tests {
    #[test]
    fn matches_phrases() {
        assert_eq!(
            super::command_for("Hey Anton what\u{2019}s the weather"),
            Some(super::Command::Weather)
        );
        assert_eq!(super::command_for("hey anton sing"), None);
    }
}
