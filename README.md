# What's this?

Fork of <https://github.com/khollbach/niri-alacritty-recent-cwd>

This is a script to get the current working directory of ~~the most recently focused Alacritty~~ currently focused window, in Niri, optionally filtered by `app_id` as argument.

## How do I use it?

```bash
$ nix run github:kratochvil-jan/niri-term-cwd
$ nix run github:kratochvil-jan/niri-term-cwd -- alacritty
$ nix run github:kratochvil-jan/niri-term-cwd -- org.wezfurlong.wezterm
```

Or consume it via the overlay provided by the flake

Then in `~/.config/niri/config.kdl`, bind it to something like:

```kdl
binds {
    Mod+T { spawn-sh "alacritty --working-directory \"$(niri-term-cwd)\""; }
    Mod+T { spawn-sh "alacritty --working-directory \"$(niri-term-cwd alacritty)\""; }
    Mod+T { spawn-sh "wezterm start --always-new-process --cwd  \"$(niri-term-cwd org.wezfurlong.wezterm)\""; }
}
```
