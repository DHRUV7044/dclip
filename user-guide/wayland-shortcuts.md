# Wayland Keyboard Shortcuts

Bind `dclip ui` to a global shortcut (such as `Super+V` or `Ctrl+Alt+V`) in your Wayland compositor.

## GNOME

1. Open **Settings** -> **Keyboard** -> **Keyboard Shortcuts** -> **View and Customize Shortcuts** -> **Custom Shortcuts**.
2. Click **+** (Add Shortcut).
3. Set:
   - **Name**: `dclip`
   - **Command**: `/home/<your-user>/.local/bin/dclip ui` (or `dclip ui` if `~/.local/bin` is in your session `PATH`)
   - **Shortcut**: Press `Super+V` or `Ctrl+Alt+V` (note: GNOME may reserve `Super+V` for notifications; `Ctrl+Alt+V` works out of the box, or you can unbind the notification shortcut first).

## Sway

Add to `~/.config/sway/config`:

```sway
bindsym $mod+v exec ~/.local/bin/dclip ui
```

Reload Sway config with `$mod+Shift+c`.

## Hyprland

Add to `~/.config/hypr/hyprland.conf`:

```ini
bind = SUPER, V, exec, ~/.local/bin/dclip ui
```
