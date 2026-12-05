//! User-visible text in Norwegian and English, chosen from the system language.

use std::sync::OnceLock;

use objc2_foundation::NSLocale;

pub struct Strings {
    pub reminder_title: &'static str,
    pub reminder_subtitle: &'static str,
    pub done: &'static str,
    snooze: &'static str,
    pub exercises: &'static [&'static str],

    next_in: &'static str,
    pub next_soon: &'static str,
    pub waiting: &'static str,
    pub paused: &'static str,
    pub showing: &'static str,
    pub show_now: &'static str,
    pub pause: &'static str,
    pub resume: &'static str,
    pub settings: &'static str,
    pub quit: &'static str,

    pub settings_title: &'static str,
    pub remind_every: &'static str,
    pub only_if_active: &'static str,
    pub snooze_for: &'static str,
    pub minutes: &'static str,
    pub launch_at_login: &'static str,
    pub play_sound: &'static str,
    pub hint: &'static str,
    pub test_reminder: &'static str,
}

impl Strings {
    pub fn snooze(&self, minutes: i64) -> String {
        self.snooze.replace("{}", &minutes.to_string())
    }

    pub fn next_in(&self, minutes: i64) -> String {
        self.next_in.replace("{}", &minutes.to_string())
    }
}

static NORWEGIAN: Strings = Strings {
    reminder_title: "På tide med en pause!",
    reminder_subtitle: "Du har sittet lenge ved tastaturet. Reis deg og rør litt på kroppen.",
    done: "Ferdig!",
    snooze: "Utsett {} min",
    exercises: &[
        "Rull skuldrene ti ganger bakover og ti ganger forover.",
        "Reis deg og strekk armene mot taket. Hold i 20 sekunder.",
        "Ta ti rolige knebøy.",
        "Legg øret mot skulderen og hold i 15 sekunder på hver side.",
        "Flett fingrene bak ryggen, løft armene og åpne brystet.",
        "Gå en tur rundt i rommet, og hent et glass vann.",
        "Stå på tå og senk deg rolig ned igjen, 15 ganger.",
        "Roter overkroppen rolig fra side til side, ti ganger hver vei.",
        "Strekk håndleddene: bøy hånden forsiktig bakover, 15 sekunder per hånd.",
        "Se på noe langt unna i 20 sekunder, og blunk godt.",
        "Ta ti armhevinger mot skrivebordet.",
        "Trekk skulderbladene sammen, hold i fem sekunder, ti ganger.",
    ],
    next_in: "Neste påminnelse om {} min",
    next_soon: "Neste påminnelse om under ett minutt",
    waiting: "Venter på tastaturaktivitet",
    paused: "Satt på pause",
    showing: "Påminnelsen vises nå",
    show_now: "Vis påminnelse nå",
    pause: "Sett på pause",
    resume: "Fortsett",
    settings: "Innstillinger…",
    quit: "Avslutt Pausetrim",
    settings_title: "Pausetrim-innstillinger",
    remind_every: "Påminn meg hver:",
    only_if_active: "Bare ved tastaturaktivitet siste:",
    snooze_for: "Utsettelse:",
    minutes: "minutter",
    launch_at_login: "Start ved pålogging",
    play_sound: "Spill lyd ved påminnelse",
    hint: "Nedtellingen starter på nytt når du har vært borte fra tastaturet \
           lenger enn aktivitetsvinduet. Da har du allerede hatt en pause.",
    test_reminder: "Vis en testpåminnelse",
};

static ENGLISH: Strings = Strings {
    reminder_title: "Time for a break!",
    reminder_subtitle: "You have been at the keyboard for a while. Get up and move a little.",
    done: "Done!",
    snooze: "Snooze {} min",
    exercises: &[
        "Roll your shoulders ten times backwards and ten times forwards.",
        "Stand up and stretch your arms towards the ceiling. Hold for 20 seconds.",
        "Do ten slow squats.",
        "Tilt your ear towards your shoulder and hold for 15 seconds on each side.",
        "Clasp your hands behind your back, lift your arms and open your chest.",
        "Walk around the room, and fetch a glass of water.",
        "Rise up on your toes and lower slowly, 15 times.",
        "Gently twist your upper body from side to side, ten times each way.",
        "Stretch your wrists: gently bend your hand backwards, 15 seconds per hand.",
        "Look at something far away for 20 seconds, and blink well.",
        "Do ten push-ups against your desk.",
        "Squeeze your shoulder blades together, hold for five seconds, ten times.",
    ],
    next_in: "Next reminder in {} min",
    next_soon: "Next reminder in less than a minute",
    waiting: "Waiting for keyboard activity",
    paused: "Paused",
    showing: "The reminder is showing",
    show_now: "Show Reminder Now",
    pause: "Pause",
    resume: "Resume",
    settings: "Settings…",
    quit: "Quit Pausetrim",
    settings_title: "Pausetrim Settings",
    remind_every: "Remind me every:",
    only_if_active: "Only with keyboard activity in the last:",
    snooze_for: "Snooze for:",
    minutes: "minutes",
    launch_at_login: "Launch at login",
    play_sound: "Play a sound with the reminder",
    hint: "The countdown starts over when you have been away from the keyboard \
           for longer than the activity window. You have already had a break then.",
    test_reminder: "Show a Test Reminder",
};

fn is_norwegian(language: &str) -> bool {
    let code = language.split(['-', '_']).next().unwrap_or("");
    matches!(code.to_ascii_lowercase().as_str(), "nb" | "nn" | "no")
}

/// The strings for the user's preferred language.
pub fn strings() -> &'static Strings {
    static CHOSEN: OnceLock<&'static Strings> = OnceLock::new();
    CHOSEN.get_or_init(|| {
        let preferred = NSLocale::preferredLanguages();
        match preferred.firstObject() {
            Some(language) if is_norwegian(&language.to_string()) => &NORWEGIAN,
            _ => &ENGLISH,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_norwegian() {
        assert!(is_norwegian("nb-NO"));
        assert!(is_norwegian("nn"));
        assert!(is_norwegian("no_NO"));
        assert!(!is_norwegian("en-NO"));
        assert!(!is_norwegian("nl-NL"));
    }

    #[test]
    fn both_languages_have_the_same_number_of_exercises() {
        assert_eq!(NORWEGIAN.exercises.len(), ENGLISH.exercises.len());
    }

    #[test]
    fn placeholders_are_filled_in() {
        assert_eq!(NORWEGIAN.snooze(10), "Utsett 10 min");
        assert_eq!(ENGLISH.next_in(42), "Next reminder in 42 min");
    }
}
