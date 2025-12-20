--- Update dialog.next by add n to it
--- @param n number
local function proceed(n)
	--- Controls what the next step is, starts from 1. An out of range index means the end of the dialog.
	dialog.next = dialog.next + n
end

--- Steps of the dialog, consist with functions that take nothing and return a chunk
--- For all available variables, see the corresponding rust file
steps = {
	function()
		--- harper:ignore
		--- dialog: state of the dialog
		--- defaults: default values
		--- extras: extra state
		--- Font:
		---   src: String Font's source, could be a file path, a name etc.
		---   size: f32
		---   style: [Normal, Italic, Oblique]
		---   weight: u16
		---   color: [u8; 4] rgba
		--- RichText:
		--- 	text: String the text to be rendered
		--- 	font: Option<String> Font
		local _ = 0

		--- harper:ignore
		--- Background:
		---   Color: [u8; 4] rgba
		---   Image:
		---     src: String source of the image
		---     fit_mode: [FillWidth, FillHeight, Stretch]
		---   Animation:
		---     src: String source of the animation
		---     fit_mode: [FillWidth, FillHeight, Stretch]
		---     play_mode: [Once, Loop, Pendulum]
		dialog.background = {
			Animation = {
				src = "SomeAnimation.mp4",
				fit_mode = "FillHeight",
				play_mode = "Loop",
			},
		}

		--- harper: ignore
		--- Audio: applicable for bgm, bgs, bgv and voice
		--- 	src: String source of the audio
		--- 	play_mode: [Once, Loop]
		--- 	volume_modifier: Percentage modifier
		dialog.bgm = {
			src = "SomeBGM.mp3",
			play_mode = "Loop",
			volume_modifier = 1,
		}

		--- harper:ignore
		--- Actor:
		---   name: RichText the name to show on the dialog box
		---   avatar: String the avatar to show on the dialog box
		--- actor: Actor the one who's speaking
		dialog.actor = {
			name = {
				text = extras.actors.alice.name,
				--- Or use the global variable: defaults.actor_name_font
				font = {
					src = "SomeFont.ttf",
					size = 12.0,
					style = "Italic",
					weight = 4,
					color = { 250, 5, 5, 255 },
				},
			},
			avatar = extras.actors.alice.avatars.neutral,
		}

		--- harper:ignore
		--- portraits: the portraits to show on the dialog box
		---   src: the image to show
		---   position:
		---     x
		---     y
		---   focused: whether the portrait is focused
		dialog.portraits = {
			{
				src = extras.actors.alice.portraits.neutral,
				position = { x = -0.9, y = 0.0 },
				focused = true,
			},
		}

		--- Or use the global variable: defaults.chunk_font
		dialog.chunk.font = {
			src = "SomeFont.ttf",
			size = 12.0,
			style = "Italic",
			weight = 4,
			color = { 250, 5, 5, 255 },
		}

		--- The chunk of text that need to be rendered now
		dialog.chunk.text = "Hello "

		--- NOT the end of paragraph, means it should automatically proceed
		dialog.eop = false

		proceed(1)
	end,
	function()
		dialog.chunk.text = "World"

		--- End of paragraph, means it's waiting for user input, or a timed input
		dialog.eop = true

		proceed(1)
	end,
	function()
		--- Show choices, this will pause the dialog and wait for user input
		dialog.choices = {
			{ text = string.format("It's %s.", extras.actors.alice.name), font = defaults.choice_font },
			{ text = "Does that matter?", font = defaults.choice_font },
		}

		dialog.chunk.text = "What is your name?"

		proceed(1)
	end,
	function()
		--- chosen: The result of the choices
		if dialog.chosen == 0 then
			dialog.chunk.text = string.format("It's %s, nice to meet you.", extras.actors.alice.name)
			proceed(1)
		else
			dialog.chunk.text = "You don't need to know my name."
			proceed(2)
		end
	end,
	function()
		dialog.chunk.text = "Good."
		proceed(2)
	end,
	function()
		dialog.chunk.text = "Bad."
		proceed(1)
	end,
}
