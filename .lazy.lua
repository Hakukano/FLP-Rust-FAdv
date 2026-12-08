local root = vim.fn.fnamemodify(debug.getinfo(1, "S").source:sub(2), ":p:h")

---@type LazySpec
return {
  {
    "AstroNvim/astrocore",
    ---@type AstroCoreOpts
    opts = {
      filetypes = {
        pattern = {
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
