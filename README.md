# ovenling-ui

Shared egui settings controls for Ovenling desktop apps. The host owns the
window, font and icon resources, settings model, validation and persistence.

Use `category` and `marker` for sidebar rows or `navigation_background` for a
custom row with badges. Use `heading` for a 17-point semibold section title.
The helper reserves 12 points below it. Leave space above subsequent groups
and keep dividers between rows. Use `register_section_font` for a dedicated
semibold face or configure the host's heading font. Use `section_title` inside
fixed-height lists. Place `actions` inside a horizontal footer and handle each response
in the host. The controls respect egui's animation duration and keep style changes scoped to the host settings surface.

Use `settings_style` to set type sizes, input visuals, and solid scrollbars. Put
padding inside the scroll area, leaving the scrollbar against the pane edge.
`Appearance` reports system colors without modifying an embedded editor.
Standalone windows can use `AppearanceWatcher` directly. Linux follows the
desktop settings portal with the default `portal` feature. Windows uses the
theme provided by the window host. Keep the observer alive for the window lifetime.

`identity` and `title_frame` are for desktops without native captions.
Use `switch_row` for a labeled setting or `paint_switch` for a control
in a larger field row. Supply the accessible name and checked state using the
host version of egui. Use `footer_surface` for an explicit-save window and
`page_title` for a named settings page.

Use `command` on standalone windows or `embedded_command` inside a modal.
Block commands while recording shortcuts or presenting a nested dialog.
Ctrl+S applies, Ctrl+Z undoes, Ctrl+Shift+Z redoes and Escape dismisses.
Text editors retain their own undo stack. Keep `History` limited to reversible
drafts. Render `unsaved` in a modal and close only after a successful save.

Place `tools` in the settings header or footer. Render `settings_overlay`
once per frame with an index of available fields. Ctrl+F searches all pages.
For a standalone About action, use `about_button` and call `about_dialog` while
open. Block host commands until it returns true and render `show_toast` for
copy feedback. Pass false for `show_close` to omit the footer Close button.
For additional third-party notices, use `about_dialog_with_licenses` with
the same arguments and a final closure. Call `license_section(ui, notice, links)`
for each dependency. The first line is the heading, blank lines separate
paragraphs and `links` is a slice of label and URL pairs. Notices appear
outside the collapsed MIT details. The closure may also provide an action
to open the installed license files.

Use `target` on each destination to scroll and highlight after navigation.
The host routes keys and owns unsaved edits. `history_buttons`, `change_count`
and `dirty_dot` display draft status. `shortcut_form` provides the recording
controls for local bindings. Global recording uses the hotkey editor.

Use `remember` for page and scroll position, and `saved_size` with
`remember_size` for standalone windows. These preferences use the application
state directory. `progress` delays feedback for short jobs and returns
cancellation requests. `undo_toast` requires a document revision to prevent
reverting a later edit. Use `color` for RGBA fields, including screen sampling
through the Linux desktop portal or Windows desktop.

The `tray` subcrate owns Linux StatusNotifier and Windows notification area
support. Host processes supply the icon, primary action and event callbacks.
 Use `number` for bounded values and `number_text`
for drafts that can be incomplete. Set `chevron` on combo boxes. Use `text`
for single-line fields, `invalid` for errors and `reset_row` with the inherited
value for overrides. Use `banner` and optional `error_actions` for feedback.

Apply `menu_style` inside popups. Use `menu_icon`, `menu_item`, `menu_separator`
and `submenu` with egui's popup navigation. The host supplies command labels,
shortcut hints, enabled state and actions. `tooltip` supports disabled targets.
The settings style uses a 450 ms tooltip delay and respects zero-duration motion.

Run `cargo test` and `cargo clippy --all-targets -- -D warnings`. Verify the
integration against the locked egui versions in the consuming workspaces
(0.33.3 and 0.37.0). Applications consume `ovenling-ui` and, where needed,
`ovenling-tray` from the same Git revision. Commit changes here first. Pin the
full commit ID in each consuming Cargo manifest, refresh its lockfile and update
the corresponding Nix source hash. Cookie Cutter has a second Cargo workspace
for Windows. Keep its pins aligned with the root workspace.

For a local-only revision, configure a Cargo source replacement outside the
app repositories. Use the same revision in the canonical source and its local
Git mirror. Fetch once before using `--offline`. A fresh CI checkout needs access
to the pinned revision as well.

## Desktop accessibility and visual checks

Use the exported tokens in `src/tokens.rs` for colors, type sizes, spacing,
radii and timing. Give custom interactive regions a meaningful accessible name
and keyboard focus ring. Hosts using `switch_row` supply checkbox metadata with
the checkbox role for their egui version. Ctrl+Page Up/Down cycles categories
outside text editors and modal interactions. Tab and Shift+Tab traverse controls.
For reduced motion, Windows uses the client animation setting and Linux uses
the desktop portal's GNOME animation preference when available. Set
`OVENLING_REDUCED_MOTION=1` at launch to force reduced motion.

On NixOS, enter `nix-shell gallery/shell.nix` first for the graphics and keyboard libraries.

In the standalone ovenling-ui checkout, run the interactive gallery and its
headless visual tests with the following commands.

```sh
cargo run --locked --manifest-path gallery/Cargo.toml
cargo test --locked --manifest-path gallery/Cargo.toml --no-default-features
```

The gallery uses in-memory drafts. Try both themes, the disabled, busy and
reduced motion switches, Ctrl+F, keyboard navigation and the dialogs.
The test renderer compares RGBA pixels from egui meshes against reviewed PNGs
at fixed viewport sizes, scales and times. This covers layout and painting.
Native window decoration, platform input and assistive technology still need
platform checks. The gallery workflow runs on pushes and pull requests.
Apps opt into the same renderer through the `visual-tests` feature.

For a pixel mismatch set `OVENLING_VISUAL_OUTPUT` to a scratch directory to
capture actual output. Only set `OVENLING_UPDATE_GOLDENS=1` for intentional
visual changes. Review the resulting images and rerun without the flag.
