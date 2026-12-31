use companion_core::{Part, Parts, Uses};
use dhatu::{decide, Action};

/// None of these are in the examples.
const NEW: [(&str, &str); 26] = [
    ("please take a photo of the plants", "take_picture"),
    ("can you snap a picture", "take_picture"),
    ("show me the camera", "take_picture"),
    ("play the alarm sound", "play_sound"),
    ("ring the temple bell", "play_sound"),
    ("turn the volume down a little", "set_volume"),
    ("make the sound louder", "set_volume"),
    ("how loud is the kitchen", "measure_noise"),
    ("measure the sound level", "measure_noise"),
    ("record for a minute", "record_sound"),
    ("start a voice recording", "record_sound"),
    ("make the leds red", "set_strip_color"),
    ("turn the strip orange", "set_strip_color"),
    ("dim the led strip", "set_strip_brightness"),
    ("make the leds brighter", "set_strip_brightness"),
    ("show a rainbow on the leds", "play_strip_pattern"),
    ("blink the strip", "play_strip_pattern"),
    ("tell the garden board to stop", "send_to_board"),
    ("send a message to the other esp32", "send_to_board"),
    ("switch the bedroom light on", "switch_on"),
    ("turn on the pump", "switch_on"),
    ("switch the fan off", "switch_off"),
    ("turn off the heater", "switch_off"),
    ("what is the meaning of life", ""),
    ("send a photo to my sister", ""),
    ("how far is the moon", ""),
];

#[test]
fn hears_new_sentences() {
    let parts = Parts::starter();
    let mut right = 0;
    for (text, expected) in NEW {
        let decision = decide(&parts.skill, text);
        let got = if decision.action == Action::Call { decision.tool.as_deref().unwrap_or("") } else { "" };
        // Asking back is allowed, acting wrongly isn't.
        assert!(got == expected || got.is_empty(), "{text}: {got}");
        right += usize::from(got == expected);
    }
    assert!(right >= 25, "only {right} right");
    assert_eq!(parts.tool("take_picture").unwrap().uses, Some(Uses::Camera));
    assert_eq!(parts.tool("record_sound").unwrap().uses, Some(Uses::Microphone));
}

#[test]
fn refuses_parts_it_does_not_understand() {
    let lamp = include_str!("../../parts/switch.json");
    assert!(Part::read(lamp).is_ok());
    let changes = [
        ("\"v\": 1", "\"v\": 2"),
        ("\"v\": 1", "\"v\": 1, \"run\": \"rm -rf /\""),
        ("\"driver\": \"switch\"", "\"driver\": \"laser\""),
        ("\"switch_on\"", "\"../switch\""),
        ("Switches it on", "Switches it on\u{202e}"),
        ("Switches it on", ""),
        ("\"uses\": null", "\"uses\": \"anything\""),
    ];
    for (from, to) in changes {
        let changed = lamp.replacen(from, to, 1);
        assert_ne!(changed, lamp, "{from}");
        assert!(Part::read(&changed).is_err(), "{to}");
    }
    assert!(Part::read(&format!("{lamp}{}", " ".repeat(32_000))).is_err());
    let twice = vec![Part::read(lamp).unwrap(), Part::read(lamp).unwrap()];
    assert!(Parts::new(twice, Vec::new()).is_err());
}
