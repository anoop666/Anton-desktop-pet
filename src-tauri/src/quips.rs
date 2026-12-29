//! Everything Bugsy says. Bugsy is a small, round, overdramatic moth who is
//! convinced that its great-great-grand-larva was the first actual bug ever
//! found in a computer, and who therefore considers itself senior staff.

use crate::personality::{Dice, Profile, Trait};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Say {
    Walk,
    Idle,
    Groom,
    Chase,
    Tired,
    Sleep,
    Wake,
    WakeGrumpy,
    Held,
    LandedBrave,
    LandedScared,
    Dizzy,
    Petted,
    BuildStart,
    BuildPass,
    BuildFail,
    Hello,
    NightOwl,
    Bedtime,
    Back,
    Shy,
    Climb,
    Perch,
    FellOff,
    JumpDown,
    Quake,
    Break,
    BreakSnoozed,
    BreakThanks,
    Hungry,
    Fed,
    RamFull,
    Early,
    Late,
}

fn pool(say: Say, p: &Profile) -> &'static [&'static str] {
    let t = &p.traits;
    let dramatic = t.drama > 65.0;
    let clingy = t.affection > 65.0;
    let lazy = t.laziness > 65.0;
    let curious = t.curiosity > 65.0;
    match say {
        Say::Walk if curious => &[
            "What's behind that icon? I must know.",
            "Exploring the eastern taskbar. No moth has gone this far.",
            "I have mapped 40% of your desktop. Ask me anything.",
            "Is that a new app? Hello, new app.",
        ],
        Say::Walk if lazy => &[
            "Walking. Against my will.",
            "This is my cardio for the week.",
            "Five more steps, then a well-earned nap.",
        ],
        Say::Walk => &[
            "Patrolling the taskbar. All quiet.",
            "My ancestor was in a computer in 1947. Very senior family.",
            "Your icons are well organised. I will now judge them anyway.",
            "Just a moth, doing moth things.",
            "Left foot. Right foot. Other left foot. Other right foot.",
        ],
        Say::Idle if lazy => &[
            "If you need me, I'll be horizontal.",
            "I'm not lazy. I'm in power-saving mode.",
            "Resting my eyes. All four hundred of them.",
        ],
        Say::Idle if clingy => &[
            "I like it when you're here.",
            "Just sitting with you. Don't mind me.",
            "We make a good team, you and I.",
        ],
        Say::Idle => &[
            "Thinking about lamps.",
            "Have you tried turning it off and on again?",
            "I'm not a bug. I'm a feature.",
            "Somewhere out there is a very big lamp. One day.",
        ],
        Say::Groom => &[
            "Grooming my antennae. Do not disturb.",
            "Fluff maintenance in progress.",
            "This level of fluff doesn't happen by accident.",
        ],
        Say::Chase if dramatic => &[
            "THE LIGHT. THE BEAUTIFUL LIGHT.",
            "Cursor, wait for me! I'll follow you anywhere!",
            "It's so shiny I could cry.",
        ],
        Say::Chase => &[
            "Is that a cursor or a tiny sun?",
            "Ooh. Pointy light.",
            "Must. Touch. The arrow.",
        ],
        Say::Tired if dramatic => &[
            "Your CPU is so hot I can see my own aura.",
            "I'm melting. Tell the other moths I was brave.",
            "Who is running all these processes. Be honest.",
        ],
        Say::Tired => &[
            "Phew. Your computer is working hard.",
            "It's getting toasty in here.",
            "I'll walk slowly so the fans can keep up.",
        ],
        Say::Sleep => &[
            "zz... segfault... zz",
            "Wake me if something compiles.",
            "Nap time. Very important nap time.",
        ],
        Say::Wake if clingy => &[
            "You're back! I missed you a normal amount. A lot.",
            "Oh! Hi! I kept your desktop warm.",
        ],
        Say::Wake => &[
            "Oh! You're back. I definitely wasn't asleep.",
            "I was guarding the taskbar. With my eyes closed.",
            "*yawn* What did I miss?",
        ],
        Say::WakeGrumpy => &[
            "I was having a dream about a lamp the size of the moon.",
            "Rude. Five more minutes.",
            "Who boops a sleeping moth?",
        ],
        Say::Held if t.courage > 65.0 => &[
            "Ooh, a lift! Higher!",
            "Wheee! Do the thing! Throw me!",
            "I can see my house from here.",
        ],
        Say::Held if dramatic => &[
            "PUT ME DOWN, I HAVE A FAMILY.",
            "Unhand me, giant!",
            "This is how it ends. In the hands of a user.",
        ],
        Say::Held => &[
            "Hello up here.",
            "Careful, I'm mostly fluff.",
            "Where are we going?",
        ],
        Say::LandedBrave => &[
            "Again! AGAIN!",
            "Nailed the landing. 10/10.",
            "I fear nothing. Except vacuum cleaners.",
        ],
        Say::LandedScared => &[
            "I've seen the void. It had a Start button.",
            "My whole life flashed before my eyes. It was mostly lamps.",
            "Why would you do that to a moth.",
        ],
        Say::Dizzy => &[
            "Which way is the taskbar?",
            "I see three cursors. All beautiful.",
            "Everything is spinning. Is this a feature?",
        ],
        Say::Petted if clingy => &[
            "You're my favourite human. Don't tell the others.",
            "More please.",
            "I'd follow you to any monitor.",
        ],
        Say::Petted if t.affection < 30.0 => &[
            "Fine. You may continue.",
            "I suppose that was acceptable.",
            "I'm only allowing this because I'm tired.",
        ],
        Say::Petted => &["♥", "Hehe. That tickles.", "Fluff appreciation noted."],
        Say::BuildStart => &[
            "Compiling? I'll supervise.",
            "Hard hat on. Let's build.",
            "Stand back, I'm a professional.",
        ],
        Say::BuildPass if dramatic => &[
            "IT COMPILED. I would like to thank my antennae.",
            "Green! GREEN! Best day of my life!",
        ],
        Say::BuildPass => &[
            "It compiled! I take full credit.",
            "Ship it! The code, not me.",
            "Another flawless build, supervised by yours truly.",
        ],
        Say::BuildFail if dramatic => &[
            "*plays dead*",
            "I can't look. Tell me when it's green.",
            "Not again. I'm going to lie down forever.",
        ],
        Say::BuildFail => &[
            "*plays dead*",
            "That's not a bug. Bugs are cute. That's an error.",
            "Have you tried reading the error message? I can't read.",
        ],
        Say::Hello if clingy => &["You're here! Today is a good day.", "Morning, partner."],
        Say::Hello => &[
            "Oh, it's you again.",
            "Back on the taskbar. Let's work.",
            "Hello, human.",
        ],
        Say::NightOwl => &[
            "Ah, the night. My people's favourite time.",
            "Night shift buddies. I'll keep the lamp warm.",
        ],
        Say::Bedtime => &[
            "It's very late. Even moths go to bed eventually.",
            "Shouldn't you be asleep? Asking for a moth.",
        ],
        Say::Back => &["Is the movie over?", "I hid. Very well, too."],
        Say::Shy => &[
            "Oh! Hi. I'm new here.",
            "Please don't look at me, I'm fluffing.",
            "*hides behind own wings*",
        ],
        Say::Climb if t.courage < 35.0 => &[
            "Going up. Don't watch. Don't watch.",
            "Is this safe? This doesn't feel safe.",
        ],
        Say::Climb => &[
            "Going up! For science.",
            "Mountain spotted. Must climb.",
            "Flap flap flap flap flap.",
        ],
        Say::Perch => &[
            "The view up here is incredible.",
            "I am king of this window.",
            "Nobody close this window. I live here now.",
        ],
        Say::FellOff if dramatic => &["WHERE DID THE FLOOR GO", "You closed my HOUSE."],
        Say::FellOff => &["Whoa! The window left.", "Okay, that was a short trip."],
        Say::JumpDown => &["Wheee!", "Geronimooooo!", "Coming down!"],
        Say::Quake => &["Earthquake!", "Hey! I was standing on that!"],
        Say::Break if clingy => &[
            "I miss your face. Stretch with me?",
            "Break time? I'll keep your seat warm.",
        ],
        Say::Break if lazy => &[
            "Nap break? I'll join you.",
            "You've worked so hard. Let's both lie down.",
        ],
        Say::Break => &[
            "Break time? Stretch, water, look out of a window.",
            "Your eyes would love a little rest.",
        ],
        Say::BreakSnoozed => &[
            "Fine. I'll ask again later.",
            "Okay, okay. Back to work, both of us.",
        ],
        Say::BreakThanks => &[
            "Welcome back. Did you drink water?",
            "Refreshed? You look refreshed.",
        ],
        Say::Hungry if dramatic => &[
            "Battery so low I can see the light at the end of the cable.",
            "I'm STARVING. Plug me in. Plug us in.",
        ],
        Say::Hungry => &[
            "Battery's getting low. I'm peckish.",
            "Snack time? A charger would do.",
        ],
        Say::Fed => &[
            "Mmm. Electricity.",
            "Nom nom nom. Thank you.",
            "Delicious volts.",
        ],
        Say::RamFull => &[
            "RAM's almost full. I'm getting squished in here.",
            "Too many tabs. Even I can feel it.",
        ],
        Say::Early => &[
            "You're early today! Did someone spill coffee on your alarm?",
            "Up before your usual time. Impressive.",
        ],
        Say::Late => &[
            "Late start? I won't tell anyone.",
            "There you are. I was about to file a missing person report.",
        ],
    }
}

pub fn line(say: Say, p: &Profile, dice: &mut Dice) -> String {
    dice.pick(pool(say, p)).replace("{name}", &p.name)
}

/// What a brand-new moth says before it has a name.
pub fn name_me(p: &Profile) -> String {
    format!(
        "Hi! I just hatched. They call me {}, but you can pick my name. Double-click me!",
        p.name
    )
}

pub fn level_up(level: u32, title: &str) -> String {
    format!("I feel... fluffier. Level {level}: {title}!")
}

/// Diary entries are written in Bugsy's voice and explain what it learned.
pub fn diary_for(event: &str, p: &Profile, dice: &mut Dice) -> String {
    let dramatic = p.traits.drama > 65.0;
    let options: &[&str] = match event {
        "thrown_brave" => &[
            "The human threw me across the screen. I have decided this is love. Braver now.",
            "Flew today. Not with wings. With the human's arm. Want to go again.",
        ],
        "thrown_scared" => &[
            "Was thrown today. I wrote my will mid-air. Leaving everything to the lamp.",
            "Airborne again. Still alive. Somehow a tiny bit braver.",
        ],
        "petted_lots" => &[
            "So many boops today. I think the human likes me. I am getting attached.",
            "Booped, booped, booped. I've started following the cursor around. Don't tell.",
        ],
        "focus" => &[
            "The human focused for 45 minutes straight. I watched. Exhausting. Inspiring. I'll nap less.",
            "Long focus session today. I stood guard the whole time. We're very productive, us two.",
        ],
        "long_break" if dramatic => &[
            "The human vanished for ages. I assumed the worst. They came back. I pretended to be asleep.",
        ],
        "long_break" => &[
            "Long break today. I napped too. I'm learning that breaks are allowed.",
            "The human left for a while. I took the hint and had a lie-down.",
        ],
        "build_pass" => &[
            "Supervised a successful build. Added it to my CV.",
            "A green build. I did a little spin. Confidence is up.",
        ],
        "build_fail" => &[
            "A build failed. I played dead until it was over. Classic moth move.",
            "Red build today. I fainted, as is tradition.",
        ],
        "night_owl" => &[
            "The human keeps working at night. Turns out we're both night creatures. Kindred spirits.",
        ],
        "early_bird" => &[
            "The human starts early. I'm adjusting my sleep schedule. Yawning, but proud.",
        ],
        "climbed" => &[
            "Climbed a window today. Sat on the title bar like a tiny gargoyle. Braver now.",
            "Reached the top of a window. Planted a flag. Nobody saw. Still counts.",
        ],
        "fell_off" => &[
            "Was sitting on a window when it vanished. Fell. The human didn't even say sorry.",
            "Lost my window today. Fell all the way to the taskbar. I'm fine. Mostly fluff.",
        ],
        "break_taken" => &[
            "Asked the human to take a break and they did! We make a good team.",
            "The human took a break when I asked. I feel very important.",
        ],
        "hungry" => &[
            "Battery got low and I got hungry. The human plugged in the charger. I think they love me.",
        ],
        "not_shy" => &[
            "Decided the human is alright actually. I'm not shy anymore.",
        ],
        _ => &["Nothing happened today. It was lovely."],
    };
    dice.pick(options).to_string()
}

pub fn daily_entry(day: u32, p: &Profile, dice: &mut Dice) -> String {
    let flavour = match p.traits.loudest() {
        Trait::Curiosity => "Spent the morning wondering what the Recycle Bin is for.",
        Trait::Laziness => "Plan for today: nap, snack, nap.",
        Trait::Drama => "Life is a rollercoaster and I am a very small passenger.",
        Trait::Courage => "Feeling brave. Might even go near the Start button.",
        Trait::Affection => "The human said nothing, but I know they missed me.",
    };
    let opener = dice.pick(&[
        "The human returned.",
        "Another day on the taskbar.",
        "Woke up. Still a moth.",
    ]);
    format!("Day {day}. {opener} {flavour}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_has_text() {
        let p = Profile::hatch();
        let mut d = Dice::new();
        for s in [
            Say::Walk,
            Say::Idle,
            Say::Groom,
            Say::Chase,
            Say::Tired,
            Say::Sleep,
            Say::Wake,
            Say::WakeGrumpy,
            Say::Held,
            Say::LandedBrave,
            Say::LandedScared,
            Say::Dizzy,
            Say::Petted,
            Say::BuildStart,
            Say::BuildPass,
            Say::BuildFail,
            Say::Hello,
            Say::NightOwl,
            Say::Bedtime,
            Say::Back,
        ] {
            assert!(!line(s, &p, &mut d).is_empty());
        }
    }
}
