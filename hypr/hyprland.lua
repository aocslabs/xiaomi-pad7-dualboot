-- Hyprland 0.57 for Xiaomi Pad 7 (uke). Touch first, keyboard optional.
-- Desktop shell: uke-ringan (ringan/, Rust, a few MB) or Serpantinum with quickshell/panel as fallback.
-- `uke-shell ringan` and `uke-shell penuh` switch; the choice is kept in ~/.config/aocsyslabs/mode.

-- Calibration knobs: SCALE for UI size, uke-rotate owns the orientation.
local PANEL, SCALE = "DSI-1", 2

local f = io.open((os.getenv("XDG_CONFIG_HOME") or os.getenv("HOME") .. "/.config") .. "/aocsyslabs/mode")
local light = f ~= nil and f:read("*l") == "ringan"
if f then f:close() end

hl.monitor({ output = PANEL, mode = "preferred", position = "0x0", scale = SCALE })
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = "auto" })

hl.env("XCURSOR_SIZE", "24")
hl.env("QT_QPA_PLATFORM", "wayland;xcb")
hl.env("ELECTRON_OZONE_PLATFORM_HINT", "auto")
hl.env("QT_QPA_PLATFORMTHEME", "kde") -- colours, icons and font that uke-kde-rice set

-- Blur from Pengaturan > Tampilan: mode (off, some, all), opacity in percent, window classes, strength 1 to 10
local blur, level, classes, strength = "off", 85, "", 5
local b = io.open((os.getenv("XDG_CONFIG_HOME") or os.getenv("HOME") .. "/.config") .. "/aocsyslabs/blur")
if b then
    blur, level, classes, strength = b:read("*l") or "off", tonumber(b:read("*l") or "") or 85, b:read("*l") or "", tonumber(b:read("*l") or "") or 5
    b:close()
end
if blur == "all" then hl.window_rule({ match = { class = ".*" }, opacity = level / 100 }) end
if blur == "some" then
    for c in classes:gmatch("[%w%._%-]+") do hl.window_rule({ match = { class = "(?i)" .. c:gsub("%.", "\\.") }, opacity = level / 100 }) end
end

local launcher = hl.dsp.exec_cmd("uke-shell launcher") -- Serpantinum or the fallback panel
local keyboard = hl.dsp.exec_cmd("uke-shell keyboard")

hl.on("hyprland.start", function()
    hl.exec_cmd("dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP HYPRLAND_INSTANCE_SIGNATURE")
    hl.exec_cmd("uke-shell")
    hl.exec_cmd("uke-rotate")
    hl.exec_cmd("hypridle")
    hl.exec_cmd("systemctl --user start hyprpolkitagent")
end)

hl.config({
    xwayland = { enabled = not light }, -- 60 MB for X11 apps only; read at login
    general = { gaps_in = 4, gaps_out = 8, border_size = 2, layout = "dwindle", resize_on_border = true,
        extend_border_grab_area = 24,
        col = { active_border = "rgba(ae3dfbee)", inactive_border = "rgba(4b1e8699)" } },
    decoration = { rounding = 12, shadow = { enabled = false }, blur = { enabled = blur ~= "off", size = strength + 1, passes = strength > 4 and 3 or 2 } }, -- off by default: battery
    dwindle = { preserve_split = true },
    misc = { disable_hyprland_logo = true, disable_splash_rendering = true, force_default_wallpaper = 0,
        -- true would undo uke-power-key: releasing the button already counts as a key event.
        key_press_enables_dpms = false, vrr = 1 },
    input = { kb_layout = "us", follow_mouse = 1, touchpad = { natural_scroll = true },
        touchdevice = { output = PANEL } },
    gestures = { workspace_swipe_touch = true, workspace_swipe_create_new = true },
})

hl.curve("out", { type = "bezier", points = { { 0.23, 1 }, { 0.32, 1 } } })
hl.animation({ leaf = "global", enabled = true, speed = 3, bezier = "out" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 3, bezier = "out", style = "slide" })

hl.gesture({ fingers = 3, direction = "horizontal", action = "workspace" })

-- Tablet buttons, also on the lock screen.
local held = { locked = true, repeating = true }
hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+"), held)
hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"), held)
hl.bind("XF86AudioMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"), { locked = true })
hl.bind("XF86MonBrightnessUp", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%+"), held)
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%-"), held)
hl.bind("XF86PowerOff", hl.dsp.exec_cmd("uke-power-key"), { locked = true })

local mod = "SUPER"
hl.bind(mod .. " + Return", hl.dsp.exec_cmd("foot"))
hl.bind(mod .. " + D", launcher)
hl.bind(mod .. " + K", keyboard)
hl.bind(mod .. " + Q", hl.dsp.window.close())
hl.bind(mod .. " + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind(mod .. " + F", hl.dsp.window.fullscreen())
hl.bind(mod .. " + L", hl.dsp.exec_cmd("loginctl lock-session"))
for _, d in ipairs({ "left", "right", "up", "down" }) do
    hl.bind(mod .. " + " .. d, hl.dsp.focus({ direction = d }))
end
for i = 1, 9 do
    hl.bind(mod .. " + " .. i, hl.dsp.focus({ workspace = i }))
    hl.bind(mod .. " + SHIFT + " .. i, hl.dsp.window.move({ workspace = i }))
end
hl.bind(mod .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind(mod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })
