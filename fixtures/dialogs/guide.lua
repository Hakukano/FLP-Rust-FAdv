--- Update state.next by add n to it
--- @param n number
local function proceed(n)
	--- Controls what the next step is, starts from 0. An out of range index means the end of the dialog.
	state.next = state.next + n
end

--- Steps of the dialog, consist with functions that take nothing and return a chunk
return {
	function()
		--- harper:ignore
		--- extra: Table the extra data containing game state
		--- Font:
		---   src: String Font's source, could be a file path, a name etc.
		---   size: f32
		---   style: [Normal, Italic, Oblique]
		---   weight: u16
		---   color: [u8; 4] rgba
		--- RichText:
		--- 	text: String the text to be rendered
		--- 	font: Option<String> Font
		print("noop")

		--- harper:ignore
		--- Actor:
		---   name: RichText the name to show on the dialog box
		---   avatar: String the avatar to show on the dialog box
		--- actor: Actor the one who's speaking
		state.actor.name.text = state.extra.actors.alice.name
		--- Or use the global variable: default_actor_name_font
		state.actor.name.font = {
			src = "SomeFont.ttf",
			size = 12.0,
			style = "Italic",
			weight = 4,
			color = { 250, 5, 5, 255 },
		}
		state.actor.avatar = state.extra.actors.alice.avatar.neutral

		--- harper:ignore
		--- portraits: the portraits to show on the dialog box
		---   image: the image to show
		---   position:
		---     x: offset from the bottom
		---     y: offset from the center
		---   focused: whether the portrait is focused
		state.portraits = {
			{
				image = state.extra.actors.alice.portrait.neutral,
				position = { x = 0, y = -40 },
				focused = true,
			},
		}

		--- Or use the global variable: default_chunk_font
		state.chunk.font = {
			src = "SomeFont.ttf",
			size = 12.0,
			style = "Italic",
			weight = 4,
			color = { 250, 5, 5, 255 },
		}

		--- The chunk of text that need to be rendered now
		state.chunk.text = "Hello "

		--- NOT the end of paragraph, means it should automatically proceed
		state.eop = false

		proceed(1)
	end,
	function()
		state.chunk.text = "World"

		--- End of paragraph, means it's waiting for user input, or a timed input
		state.eop = true

		proceed(1)
	end,
	function()
		--- Show choices, this will pause the dialog and wait for user input
		state.choices = {
			{ text = "It's Alice.", font = default_choice_font },
			{ text = "Does that matter?", font = default_choice_font },
		}

		state.chunk.text = "What is your name?"

		proceed(1)
	end,
	function()
		--- chosen: The result of the choices
		if state.chosen == 0 then
			state.chunk.text = "It's Alice, nice to meet you."
			proceed(1)
		else
			state.chunk.text = "You don't need to know my name."
			proceed(2)
		end
	end,
	function()
		state.chunk.text = "Good."
		proceed(2)
	end,
	function()
		state.chunk.text = "Bad."
		proceed(1)
	end,
}
