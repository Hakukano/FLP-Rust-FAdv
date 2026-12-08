local root = vim.fn.fnamemodify(debug.getinfo(1, "S").source:sub(2), ":p:h")

---@type LazySpec
return {
  {
    "AstroNvim/astrocore",
    init = function() vim.treesitter.language.register("luau", "luaudef") end,
    ---@type AstroCoreOpts
    opts = {
      filetypes = {
        pattern = {
          [".*%.d%.luau"] = "luaudef",
          [".*/fixtures/scripts/.*%.lua"] = "luau",
        },
      },
    },
  },
  {
    "AstroNvim/astrolsp",
    ---@type AstroLSPOpts
    opts = {
      config = {
        luau_lsp = {
          cmd = {
            "luau-lsp",
            "lsp",
            "--definitions=" .. root .. "/fadv.d.luau",
            "--definitions=" .. root .. "/fixtures/extras.d.luau",
          },
          settings = {
            ["luau-lsp"] = {
              platform = { type = "standard" },
              sourcemap = { enabled = false },
            },
          },
        },
      },
    },
  },
}
