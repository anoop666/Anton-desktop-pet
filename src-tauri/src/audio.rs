//! Is anything playing? Reads the overall output level of the default speakers
//! (the same number as the volume mixer's green bar). No sound is recorded.

#[cfg(windows)]
pub struct Meter {
    meter: Option<windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation>,
}

#[cfg(windows)]
impl Meter {
    pub fn new() -> Self {
        use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
        use windows::Win32::Media::Audio::{
            eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        // SAFETY: plain COM set-up on the sensors thread.
        let meter = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .and_then(|e| e.GetDefaultAudioEndpoint(eRender, eConsole))
                .and_then(|d| d.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None))
                .ok()
        };
        Meter { meter }
    }

    /// Peak level from 0 to 1, or 0 if there's no output device.
    pub fn peak(&mut self) -> f32 {
        match &self.meter {
            // SAFETY: simple getter on a live COM object.
            Some(m) => unsafe { m.GetPeakValue().unwrap_or(0.0) },
            None => 0.0,
        }
    }
}

#[cfg(not(windows))]
pub struct Meter;

#[cfg(not(windows))]
impl Meter {
    pub fn new() -> Self {
        Meter
    }
    pub fn peak(&mut self) -> f32 {
        0.0
    }
}
