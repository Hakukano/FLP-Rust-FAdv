export type Color = { number }

export type Vec2 = {
	x: number,
	y: number,
}

export type FontStyle = "Normal" | "Italic" | "Oblique"

export type Font = {
	--- Font's source, could be a file path, a name etc.
	src: string,
	size: number,
	style: FontStyle,
	weight: number,
	--- R, G, B, A, each from 0 to 255
	color: Color,
}

export type RichText = {
	text: string,
	font: Font,
}

export type FitMode = "FillWidth" | "FillHeight" | "Stretch"

export type BackgroundImage = {
	src: string,
	fit_mode: FitMode,
}

export type BackgroundAnimation = {
	src: string,
	fit_mode: FitMode,
	play_mode: "Once" | "Loop" | "Pendulum",
}

export type Background = { Color: Color } | { Image: BackgroundImage } | { Animation: BackgroundAnimation }

export type Frame = {
	top_left: string,
	top: string,
	top_right: string,
	right: string,
	bottom_right: string,
	bottom: string,
	bottom_left: string,
	left: string,
}

export type TextBox = {
	position: Vec2,
	size: Vec2,
	frame: Frame,
	background: Background,
}

export type Actor = {
	--- The name shown on the dialog box
	name: RichText,
	--- The avatar shown on the dialog box. Hidden if nil
	avatar: string?,
}

export type Portrait = {
	src: string,
	position: Vec2,
	focused: boolean,
}

export type Audio = {
	src: string,
	play_mode: "Once" | "Loop",
	--- volume * volume_modifier / 100
	volume_modifier: number,
}

export type Defaults = {
	mspc: number,
	text_box: TextBox,
	chunk_font: Font,
	actor_name_font: Font,
	choice_font: Font,
}

export type Dialog = {
	--- The next step to run, from 1. An index past the last step ends the dialog
	next: number,
	--- Pause for this many milliseconds
	pause: number,
	--- End of paragraph: wait for the user before the next step
	eop: boolean,
	text_box: TextBox,
	--- Milliseconds per character
	mspc: number,
	--- The text to render now
	chunk: RichText,
	--- If set, show these choices and wait for the user
	choices: { RichText }?,
	--- The chosen choice, counting from 0
	chosen: number?,
	--- The portraits shown above the dialog box
	portraits: { Portrait }?,
	--- The one who's speaking
	actor: Actor?,
	--- The full screen background
	background: Background?,
	--- Background music
	bgm: Audio?,
	--- Background sound effect
	bgs: Audio?,
	--- Background voice acting
	bgv: Audio?,
	--- Voice acting
	voice: Audio?,
}

declare dialog: Dialog
declare defaults: Defaults
