use mlua::{Lua, LuaSerdeExt, Table};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{defaults::Defaults, dialog::Dialog, error::Result, rich_text::RichText};

const STEPS_KEY: &str = "steps";
const DEFAULTS_KEY: &str = "defaults";
const DIALOG_KEY: &str = "dialog";
const EXTRAS_KEY: &str = "extras";

fn new_lua() -> Result<Lua> {
    let lua = Lua::new();
    #[cfg(feature = "luau")]
    lua.sandbox(true)?;
    Ok(lua)
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Script<Extras> {
    pub defaults: Defaults,
    pub dialog: Dialog,
    pub extras: Extras,
    pub steps: String,
}

impl<Extras> Script<Extras>
where
    Extras: DeserializeOwned + Serialize,
{
    pub fn new(defaults: Defaults, extras: Extras, steps: String) -> Self {
        let dialog = Dialog {
            next: 1,
            pause: 0,
            eop: true,
            text_box: defaults.text_box.clone(),
            mspc: defaults.mspc,
            chunk: RichText {
                text: String::new(),
                font: defaults.chunk_font.clone(),
            },
            choices: None,
            chosen: None,
            portraits: None,
            actor: None,
            background: None,
            bgm: None,
            bgs: None,
            bgv: None,
            voice: None,
        };
        Self {
            defaults,
            dialog,
            extras,
            steps,
        }
    }

    pub fn is_finished(&self) -> Result<bool> {
        let lua = new_lua()?;
        lua.load(self.steps.as_str()).exec()?;
        let total = lua.globals().get::<Table>(STEPS_KEY)?.len()? as usize;
        Ok(self.dialog.next > total)
    }

    pub fn proceed(&mut self) -> Result<()> {
        let lua = new_lua()?;

        let globals = lua.globals();
        globals.set(DEFAULTS_KEY, lua.to_value(&self.defaults)?)?;
        globals.set(DIALOG_KEY, lua.to_value(&self.dialog)?)?;
        globals.set(EXTRAS_KEY, lua.to_value(&self.extras)?)?;

        lua.load(format!(
            "{}\n{}[{}]()",
            self.steps, STEPS_KEY, self.dialog.next
        ))
        .exec()?;

        self.dialog = lua.from_value(globals.get(DIALOG_KEY)?)?;
        self.extras = lua.from_value(globals.get(EXTRAS_KEY)?)?;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn globals_writable() {
        let lua = new_lua().unwrap();

        lua.load("x = 1").exec().unwrap();

        assert_eq!(lua.globals().get::<i32>("x").unwrap(), 1);
    }

    #[cfg(feature = "luau")]
    #[test]
    fn libraries_read_only() {
        let lua = new_lua().unwrap();

        assert!(lua.load("string.upper = nil").exec().is_err());
    }
}
