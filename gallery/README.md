# Community theme gallery

The themes listed in [`index.toml`](index.toml) show up in the editor's
**Gallery** (Appearance › Gallery…) and in `lf theme gallery`. Install one with
`lf theme install <id>`; it goes to your library (`~/LinuxFactory/themes`) and
is applied like a built-in theme.

## Share a theme

1. Make your look in the editor, then **Appearance › Save as theme…**, or
   `lf theme export my-os.lf.toml --name "My theme" -o themes/`.
2. Put the `.toml` file (and its wallpaper, if it is not a built-in one) in
   `gallery/themes/`.
3. Add an entry to `index.toml`: `id` (same as in the file), `name`, `desc`,
   `author`, `tags`, `file`, and four `preview` colors (background, surface,
   accent, foreground).
4. Open a pull request. CI imports every theme of the index the way users do.

## What a shared theme can contain

A theme is the look only: appearance (colors, fonts, windows, animations,
terminal, boot), bar, dock, desktop widgets and the startup scene. It is
checked when imported:

- the wallpaper is a built-in one (`builtin:<id>`) or a png/jpg/webp/svg file
  next to the theme file (8 MB at most);
- startup commands may only launch an app of the catalog, with plain
  arguments (no shell operators); others are removed;
- widgets may not point to files of your computer;
- colors, sizes and modules must pass the recipe validation;
- an id may not reuse a built-in theme's id.

Themes are original work or clearly inspired (say so in `desc`); do not copy
assets you have no right to share.
