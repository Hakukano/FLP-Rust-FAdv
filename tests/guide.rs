use std::{collections::HashMap, fs::read_to_string, path::Path};

use flp_rust_fearless_adventurer::{
    defaults::Defaults, font::Font, font_style::FontStyle, script::Script,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct ExtraActor {
    name: String,
    avatars: HashMap<String, String>,
    portraits: HashMap<String, String>,
}

#[derive(Deserialize, Serialize)]
struct Extras {
    actors: HashMap<String, ExtraActor>,
}

fn initialize_script() -> Script<Extras> {
    let font = Font {
        src: "MyFont".to_string(),
        size: 12.0,
        style: FontStyle::Normal,
        weight: 4,
        color: [255, 255, 255, 255],
    };
    let defaults = Defaults {
        chunk_font: font.clone(),
        actor_name_font: font.clone(),
        choice_font: font,
    };
    let extras = Extras {
        actors: HashMap::from_iter([(
            "alice".to_string(),
            ExtraActor {
                name: "Alice".to_string(),
                avatars: HashMap::from_iter([("neutral".to_string(), "neutral.png".to_string())]),
                portraits: HashMap::from_iter([("neutral".to_string(), "neutral.png".to_string())]),
            },
        )]),
    };
    let steps = read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join("scripts")
            .join("guide.lua"),
    )
    .unwrap();

    Script::new(defaults, extras, steps)
}

#[test]
fn step_1() {
    let mut script = initialize_script();
    script.proceed().unwrap();
    assert_eq!(script.dialog.chunk.text, "Hello ");
    assert!(!script.dialog.eop);
    assert!(!script.is_finished().unwrap());
}

#[test]
fn step_2() {
    let mut script = initialize_script();
    script.proceed().unwrap();
    script.proceed().unwrap();
    assert_eq!(script.dialog.chunk.text, "World");
    assert!(script.dialog.eop);
    assert!(!script.is_finished().unwrap());
}

#[test]
fn step_3() {
    let mut script = initialize_script();
    script.proceed().unwrap();
    script.proceed().unwrap();
    script.proceed().unwrap();
    assert_eq!(script.dialog.chunk.text, "What is your name?");
    assert!(script.dialog.eop);
    assert!(!script.is_finished().unwrap());
    assert_eq!(
        script
            .dialog
            .choices
            .as_ref()
            .unwrap()
            .first()
            .unwrap()
            .text,
        "It's Alice."
    );
}

#[test]
fn step_4_choice_2() {
    let mut script = initialize_script();
    script.proceed().unwrap();
    script.proceed().unwrap();
    script.proceed().unwrap();
    script.dialog.chosen = Some(1);
    script.proceed().unwrap();
    assert_eq!(script.dialog.chunk.text, "You don't need to know my name.");
    assert!(script.dialog.eop);
    assert!(!script.is_finished().unwrap());
}

#[test]
fn step_5_choice_2() {
    let mut script = initialize_script();
    script.proceed().unwrap();
    script.proceed().unwrap();
    script.proceed().unwrap();
    script.dialog.chosen = Some(1);
    script.proceed().unwrap();
    script.proceed().unwrap();
    assert_eq!(script.dialog.chunk.text, "Bad.");
    assert!(script.dialog.eop);
    assert!(script.is_finished().unwrap());
}
