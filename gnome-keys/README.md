# gnome-shell-extension-asus-zenbook-duo-ux8406-keys

**A GNOME Shell extension for the ASUS Zenbook Duo UX8406 and UX8407. It gives a
function to two keys of the keyboard that need the desktop, gives each
touchscreen its screen, and keeps the brightness of the two screens together.
Enable it one time after the installation; the keys need the keyboard package.**

## Keys

- The key right of F12 switches the lower screen on and off. The change is for
  the session only; the saved `monitors.xml` does not change. With the keyboard
  on the lower screen, the key does nothing.
- F8 swaps the windows of the two screens.

The package [asus-zenbook-duo-ux8406-keyboard-bpf](../keyboard-bpf/README.md) is
necessary: it makes the keyboard send these keys, as `XF86Launch9` and `F19`.

## Brightness

The lower screen gets the same place in its brightness range as the upper
screen, through GNOME Shell. The extension sets it at the start, when the upper
screen changes, and when a monitor comes back. A change of the lower screen
alone is set back to that place. The extension does nothing on a GNOME Shell
that cannot read the brightness of a monitor. This is not verified on the
hardware: the check is below, in [Test](#test).

## Touch

Without a setting, GNOME gives the two touchscreens to the upper screen: the two
screens have the same size and say that they are the same monitor. A touch on
the lower screen then acts on the upper screen.

The extension sets the screen for each touchscreen and for each pen, in GNOME's
setting `output` of the device (`org.gnome.desktop.peripherals.touchscreen` and
`.tablet`), with the connector as the fourth value. It reads the ids of the
touch controllers from the machine. It does not change a setting that you made,
and the settings stay when the extension is disabled. To go back to GNOME's own
choice:

```sh
dconf reset -f /org/gnome/desktop/peripherals/touchscreens/
dconf reset -f /org/gnome/desktop/peripherals/tablets/
```

What is tested on the hardware, also touch and the pen:
[Test reports](../README.md#test-reports).

## Use

Install the package (refer to the [README](../README.md#installation)), log in
again, then enable the extension:

```sh
gnome-extensions enable asus-zenbook-duo-ux8406-keys@cceelen.github.io
```

On a machine that is not a UX8406 or UX8407, the extension binds no key and sets
nothing. The UX8407 is not tested.

GNOME Shell 45 to 51 is declared.

## Test

```sh
meson test -C build --suite gnome-keys
```

The logic is in the modules without GNOME imports, which the tests load;
`display.js` calls `org.gnome.Mutter.DisplayConfig`. For the files that the two
extensions share, and for an installation from the tree, refer to
[CONTRIBUTING.md](../CONTRIBUTING.md#an-extension-without-a-package).

`tests/verify.js` is a manual check in a GNOME session. It asks Mutter to verify
the current layout and the layout that the key requests. It applies nothing.

```sh
gjs -m tests/verify.js
```

The brightness needs a manual check in a GNOME session, with the extension
enabled and the two screens on. In each case, the lower screen must get the
place of the upper screen one time, and must not flicker:

1. Change the brightness of the upper screen with the keys.
2. Change the brightness of the lower screen alone, where GNOME Shell has a
   control for it.
3. Put the keyboard on the lower screen, change the brightness of the upper
   screen, and take the keyboard off.
4. Suspend and resume.

Flicker shows that GNOME Shell and the extension set the value against each
other. The values of GNOME Shell are in the property `Backlight`:

```sh
busctl --user get-property org.gnome.Mutter.DisplayConfig \
  /org/gnome/Mutter/DisplayConfig org.gnome.Mutter.DisplayConfig Backlight
```
