use std::collections::BTreeSet;

use fearless_adventurer::{
    actor::Actor,
    audio::{Audio, PlayMode},
    background::{Background, FitMode, PlayMode as AnimationMode},
    defaults::Defaults,
    font::Font,
    font_style::FontStyle,
    frame::Frame,
    portrait::Portrait,
    rich_text::RichText,
    script::Script,
    text_box::TextBox,
    vec2::Vec2,
};
use mlua::{Lua, LuaSerdeExt, Value};
use serde::Serialize;

const DEFINITIONS: &str = include_str!("../fadv.d.luau");

fn declared(name: &str) -> BTreeSet<String> {
    DEFINITIONS
        .lines()
        .skip_while(|line| *line != format!("export type {} = {{", name))
        .skip(1)
        .take_while(|line| *line != "}")
        .map(str::trim)
        .filter(|line| !line.starts_with("--"))
        .filter_map(|line| line.split_once(':'))
        .map(|(field, _)| field.to_string())
        .collect()
}

fn keys(lua: &Lua, value: &impl Serialize) -> BTreeSet<String> {
    let Value::Table(table) = lua.to_value(value).unwrap() else {
        panic!("not a table");
    };
    table
        .pairs::<String, Value>()
        .map(|pair| pair.unwrap().0)
        .collect()
}

fn font() -> Font {
    Font {
        src: "font".to_string(),
        size: 12.0,
        style: FontStyle::Normal,
        weight: 4,
        color: [255, 255, 255, 255],
    }
}

fn text() -> RichText {
    RichText {
        text: "text".to_string(),
        font: font(),
    }
}

fn audio() -> Audio {
    Audio {
        src: "audio.ogg".to_string(),
        play_mode: PlayMode::Once,
        volume_modifier: 100,
    }
}

fn defaults() -> Defaults {
    Defaults {
        mspc: 100,
        text_box: TextBox {
            position: Vec2 { x: 0.0, y: 0.0 },
            size: Vec2 { x: 500.0, y: 200.0 },
            frame: Frame {
                top_left: String::new(),
                top: String::new(),
                top_right: String::new(),
                right: String::new(),
                bottom_right: String::new(),
                bottom: String::new(),
                bottom_left: String::new(),
                left: String::new(),
            },
            background: Background::Color([0, 0, 0, 255]),
        },
        chunk_font: font(),
        actor_name_font: font(),
        choice_font: font(),
    }
}

#[test]
fn definitions_match_the_lua_tables() {
    let lua = Lua::new();
    let defaults = defaults();
    let portrait = Portrait {
        src: "portrait.png".to_string(),
        position: Vec2 { x: 0.0, y: 0.0 },
        focused: true,
    };
    let actor = Actor {
        name: text(),
        avatar: Some("avatar.png".to_string()),
    };
    let image = Background::Image {
        src: "image.png".to_string(),
        fit_mode: FitMode::Stretch,
    };
    let animation = Background::Animation {
        src: "animation.webm".to_string(),
        fit_mode: FitMode::Stretch,
        play_mode: AnimationMode::Loop,
    };
    let mut dialog = Script::new(defaults.clone(), (), String::new()).dialog;
    dialog.choices = Some(vec![text()]);
    dialog.chosen = Some(0);
    dialog.portraits = Some(vec![portrait.clone()]);
    dialog.actor = Some(actor.clone());
    dialog.background = Some(image.clone());
    dialog.bgm = Some(audio());
    dialog.bgs = Some(audio());
    dialog.bgv = Some(audio());
    dialog.voice = Some(audio());

    assert_eq!(keys(&lua, &dialog), declared("Dialog"));
    assert_eq!(keys(&lua, &defaults), declared("Defaults"));
    assert_eq!(keys(&lua, &defaults.text_box), declared("TextBox"));
    assert_eq!(keys(&lua, &defaults.text_box.frame), declared("Frame"));
    assert_eq!(keys(&lua, &defaults.text_box.position), declared("Vec2"));
    assert_eq!(keys(&lua, &font()), declared("Font"));
    assert_eq!(keys(&lua, &text()), declared("RichText"));
    assert_eq!(keys(&lua, &actor), declared("Actor"));
    assert_eq!(keys(&lua, &portrait), declared("Portrait"));
    assert_eq!(keys(&lua, &audio()), declared("Audio"));

    let variant = |background: &Background| {
        let Value::Table(table) = lua.to_value(background).unwrap() else {
            panic!("not a table");
        };
        let (name, inner) = table.pairs::<String, Value>().next().unwrap().unwrap();
        (name, inner)
    };
    let fields = |value: Value| match value {
        Value::Table(table) => table
            .pairs::<String, Value>()
            .map(|pair| pair.unwrap().0)
            .collect::<BTreeSet<_>>(),
        _ => panic!("not a table"),
    };
    let (color, _) = variant(&defaults.text_box.background);
    let (image_name, image_fields) = variant(&image);
    let (animation_name, animation_fields) = variant(&animation);
    let background = DEFINITIONS
        .lines()
        .find_map(|line| line.strip_prefix("export type Background = "))
        .unwrap()
        .split('|')
        .filter_map(|variant| variant.trim().trim_start_matches("{ ").split_once(':'))
        .map(|(name, _)| name.to_string())
        .collect::<BTreeSet<_>>();

    assert_eq!(
        background,
        BTreeSet::from([color, image_name, animation_name])
    );
    assert_eq!(fields(image_fields), declared("BackgroundImage"));
    assert_eq!(fields(animation_fields), declared("BackgroundAnimation"));
}

#[cfg(feature = "luau")]
#[test]
fn definitions_are_valid_luau() {
    let types = DEFINITIONS
        .lines()
        .filter(|line| !line.starts_with("declare "))
        .collect::<Vec<_>>()
        .join("\n");

    Lua::new().load(types).exec().unwrap();
}
