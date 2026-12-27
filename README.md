# Kaggiguy's SSBU REMATCH Quality of Life Mod v1.0.1

Start-button skip, instant rematch and name tag swap for Super Smash Bros. Ultimate (Skyline plugins).

Two small offline quality-of-life plugins for Super Smash Bros. Ultimate on a modded Switch.
For **offline play on Switch, game version 13.0.4 only**. This release does not add 13.0.5 support.

## What's new in v1.0.1

- Fixed the black background when entering the secret stage during the winner's grey stripes. Press the combo once and release it. If the stage is stopped, the plugin waits for it to resume.
- Fixed the regular rematch combo triggering during a secret-stage fight. Rematch controls now apply only on the results screen.
- The results plugin checks the expected 13.0.4 code and function table before installing its hooks. Tag Swap is unchanged.

## results_control_v2: rematch from the results screen

On the offline results screen:

| Input | What happens |
|---|---|
| Start | Leave results straight to stage select (no A presses) |
| L/ZL + R/ZR + A + Start | **Rematch**: straight back into a new match, same stage, same fighters. No stage or character select |
| L/ZL + R/ZR + A + B + Start | Secret combo: restart into the hidden results stage (stage effects can vary with winning character) |

Any controller works. You can rematch as many times as you like in a row.

## tag_swap: change your name tag mid-match

During an offline match (also while paused), hold two shoulder buttons (L+R, ZL+ZR, or SL+SR on a
sideways Joy-Con) and press **D-pad Right or X** for the next tag, **D-pad Left or Y** for the previous
one. Each controller changes its own player's tag.

One press changes the name above the fighter and by the damage counter, that tag's saved controller
settings (button mapping, tap jump, ...), the name on the results screen, and the tag remembered for
the next character select. Players can't share a tag. Works for one to four players, and each controller changes its own player's tag even when players joined character select in a different order than their controller ports.

## Requirements

- Switch with Atmosphere, Skyline and ARCropolis, game version 13.0.4
- Offline play only. Not tested on emulators.

## Install

Download [Kaggiguys-QoL-Mod-v1.0.1.zip](https://github.com/kaggiguy/kaggiguys-qol-mod/releases/download/1.0.1/Kaggiguys-QoL-Mod-v1.0.1.zip). GitHub's automatic source archives do not contain the plugins.

1. Close the game. If updating, back up the existing plugins and keep your settings files.
2. Extract the ZIP and copy the `atmosphere` folder to the root of your SD card. Merge folders and replace matching files.
3. Check that `libresults_control.nro` and `libtag_swap.nro` are in `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/`. Avoid running a second copy of the results plugin under another name.

## Optional settings

`sd:/results_control_v2.txt`, one `key=value` per line. The plugin creates this file with the defaults on first run:

| Key | Default | Meaning |
|---|---|---|
| min_results_ms | 3500 | Milliseconds before results shortcuts become available. Values below 3500 are raised to 3500 to prevent early restarts. |
| start_hold_ms | 100 | How long Start must be held |
| hide_ms | 1000 | How long the combo's buttons are hidden from the game |
| enable_restart | 1 | Secret hidden-stage combo on/off |
| enable_exit | 1 | Start-alone exit on/off |
| enable_rematch | 1 | Main rematch combo on/off |
| secret_wait_ms | 120 | How long to wait for B before treating the combo as a plain rematch |
| swap_at_unlock | 1 | Internal: where the saved match request is swapped in |
| restore_ids | 1 | Internal: safety net that restores fighter ids |

The results log identifies this build as `visibility-02`. For bug reports, share the relevant lines from `sd:/results_control_v2_log.txt` or `sd:/tag_swap_log.txt` after removing any private player names.

## Known limits

- Other game versions are unsupported and may crash. Use these plugins offline only.
- Rematch repeats the **last match you started from character select**. If you have not started one
  since boot, it logs "no saved match request yet" and does nothing.
- Tested with both plugins installed together on a Switch. Not yet tested: 5 or more human players.
- Not planned: a pause-menu entry for tag swap. Maybe later: Yes/No rematch popup, stage-only and
  character-only rematch.

## Building from source

Run `cargo skyline build --release` inside each project under `plugins/` using cargo-skyline and nightly Rust. Look in `target/aarch64-skyline-switch/release/` for the built files. Rename `libresults_controlv2.nro` to `libresults_control.nro` before installation. Keep the name `libtag_swap.nro`.

The [source code for v1.0.1](https://github.com/kaggiguy/kaggiguys-qol-mod/tree/1.0.1) is available under the [AGPL-3.0 license](https://github.com/kaggiguy/kaggiguys-qol-mod/blob/1.0.1/LICENSE).

## Credits

- **HewDraw Remix** (HDR-Development): the byte-pattern method for finding the game state object, and
  the tag table / controller mapping layout. Licensed AGPL-3.0.
- **Ultimate Training Modpack**, **results-screen-skip** (jugeeya): reference for hooks and the
  results-screen check.
- **ARCropolis** (Raytwo), **Skyline** (skyline-dev), **skyline-rs** and **smash-rs** crates.
- Reverse engineering, testing and ideas: Kaggiguy.
- Development included AI assistance from Claude and OpenAI Codex.
