--- Steps of the dialog, consist with functions that take nothing and return a chunk
return {
	function()
		-- actor: the one who's speaking
		--   name: the name to show on the dialog box
		--   avatar: the avatar to show on the dialog box
		-- extra: the extra data containing game state
		state.actor = {
			name = state.extra.actors.alice.name,
			avatar = state.extra.actors.alice.avatar.neutral,
		}

		-- portraits: the portraits to show on the dialog box
		--   image: the image to show
		--   position:
		--     x: offset from the bottom
		--     y: offset from the center
		--   focused: whether the portrait is focused
		state.portraits = {
			{
				image = state.extra.actors.alice.portrait.neutral,
				position = { x = 0, y = -40 },
				focused = true,
			},
		}

		--- index: controls what the next step is, starts from 0
		state.index = 1

		return "Hello "
	end,
	function()
		state.index = 2

		return "World"
	end,
	function()
		state.index = 3

		--- Return nil to indicate the end of the paragraph
		return nil
	end,
	function()
		state.index = 4

		return "What is your name?"
	end,
	function()
		--- choices: Show choices, this will pause the dialog and wait for user input
		state.choices = {
			"It's Alice.",
			"Does that matter?",
		}

		state.index = 5

		return nil
	end,
	function()
		--- result: The result of the choices
		if state.chosen == 0 then
			state.index = 6
			return "It's Alice, nice to meet you."
		else
			state.index = 7
			return "You don't need to know my name."
		end
	end,
	function()
		state.index = 8

		return "Good"
	end,
	function()
		state.index = 8

		return "Bad"
	end,
	function()
		--- Set index to nil to indicate the end of the dialog
		state.index = nil

		return "..."
	end,
}
