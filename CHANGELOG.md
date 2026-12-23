# Changelog

All notable changes to **FerrisFilter** are documented here.

The format is based on [Keep a
Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> **Maintenance:** each milestone's section is drafted once, at the
> end of the milestone, and reviewed by the author. `[Unreleased]`
> holds only changes made between milestones.

## [Unreleased]

## [0.9.3] - 2026-12-23

**Path of Exile 2 1.0.1** — art for the new items.

### Added

- Item art and fallback prices for the new 1.0.1 items.

### Fixed

- Filter error from a base item renamed in 1.0.1 (Runemastered
  Reckoner Jacket).

## [0.9.2] - 2026-12-21

**Pinnacle keys** — the tradeable keys, not their quest copies.

### Fixed

- Sevira's Signets and the Crisis and Calamity Fragments were never
  highlighted: their economy rules named the class of the quest item
  you get on the first drop (or none) instead of **Pinnacle Keys**.
  Quest items stay out of the economy section.
- Inscribed Ultimatum was no longer highlighted since 0.9.1: its
  economy rules named the wrong item class.

## [0.9.1] - 2026-12-21

**Conquerors of Wraeclast economy** — the missing league items, and
economy rules that never matched.

### Added

- Missing Conquerors of Wraeclast items in the economy.

### Fixed

- Ancient Bones (Jawbone, Collarbone, Rib, Cranium) were never
  highlighted: their economy rules named the wrong item class. They
  now have their own **Ancient Bones** economy section.
- Pinnacle keys were never highlighted either, for the same reason.
  Every synced item now takes its class from the game's own data.

## [0.9.0] - 2026-12-17

**Rule Inspect and list toggles** — a pick now shows which rules
catch the item, and single entries of a list can be switched off.

### Added

- **Rule Inspect:** picking an item first lists the rules of your
  filter that catch it, in order (with `Continue` rules on the way)
  and whether it ends up shown or hidden, or `No rule: game default`.
  Click a rule to open it for editing on the Rules tab; the picker
  stays open. **New rule** goes on to the picker you know, to make a
  new rule for the item. Conditions the copied item cannot answer,
  such as Area Level or mods, count as not matching, so a rule using
  one is not listed.
- Each entry of a BaseType or mod-name list has a show / hide toggle.
  A hidden entry moves to the end of the list and stays in the filter
  as a `# ff:off` comment on the same line, so the game ignores it.
  The last shown entry of a list cannot be hidden.

## [0.8.4] - 2026-12-17

**Patch 1.0.0c names** — the renamed crafting currencies, and
Wombgifts beside Breachstones.

### Changed

- Crimson Copper, Crimson Leather and Crimson Silver are now Sanguar
  Resin, Sanguar Thread and Sanguar Oil, as renamed in patch 1.0.0c.
  The fallback prices and the item picker use the new names. A rule
  in your own filter that still names the old ones no longer matches
  in game; rename them by hand.
- Wombgifts moved from the **Other** class group to **Endgame**,
  right after Breachstones.

## [0.8.3] - 2026-12-16

**More classes and unique art** — the rest of the item classes and
unique art for relics and tablets.

### Added

- The rule editor's class picker has four new groups: **Currency**,
  **Gems**, **Endgame** and **Other**, with classes such as Omen,
  Augment, Waystones, Tablet, Fragments, Relics and Quest Items.
  The item picker also offers them as a class group.
- Unique relics and unique tablets show unique art in the item
  picker. The game has no art per unique for these, so every unique
  of the same base shows the same art.

### Changed

- A section's up and down arrows now move the whole section, with
  its rules, past the section above or below it.

## [0.8.2] - 2026-12-11

**New item art** — icons from the Path of Exile 2 1.0 client.

### Added

- Unique items show their own art in the item picker. A unique you
  have not identified yet still shows its base item.

### Changed

- The item icons come from the 1.0 client: the new swords, daggers,
  traps and shields have their art, and so does every item in the
  fallback prices. The new uniques make the download about 4 MB
  larger.

## [0.8.1] - 2026-12-11

**Path of Exile 2 1.0** — ready for Conquerors of Wraeclast on day
one.

### Added

- The 1.0 weapon classes **One Hand Swords**, **Two Hand Swords**,
  **Daggers** and **Traps** are in the rule editor's class picker,
  and the item picker handles items of these classes like other
  weapons.
- The 1.0 shield classes **Tower Shields**, **Crest Shields** and
  **Targes** are in the class picker, and the item picker handles
  them like other armour.
- Names in a rule's lists (base types, mod names, other classes) are
  now selectable text: drag over a name and press `Ctrl+C` to copy
  it into another rule. This works in the read-only economy rules
  too.
- Fallback prices include the new 1.0 currency: the castle crafting
  materials (irons, hides, golds and the rest), the Bloodvials, Mark
  of Silas, Soul Core of Vizoma and Sevira's Signets. Their tiers
  are a first guess until the league shows real prices.

### Changed

- `Shields` is no longer a class in the class picker, since 1.0
  split it into Tower Shields, Crest Shields and Targes. Rules that
  still name `Shields` load as written; `Class "Shields"` still
  catches Tower and Crest Shields but not Targes.

### Removed

- The Chaotic Ritual Omens that 1.0 removed are no longer in the
  fallback prices.

## [0.8.0] - 2026-12-07

**Item Picker** — hover an item in game, press a hotkey, and turn it
into a filter rule.

### Added

- **Item picker**: hover an item in your inventory, stash or an item
  tooltip and press `Ctrl+Shift+F`. FF copies the item and opens a
  picker over the game, drawn like the game's item tooltip with the
  item's icon under it. Each line is one property (base, rarity,
  defences, quality, sockets, stack size, tiers, corrupted): click it
  to change it, right-click to step back, and pick a style. For now
  the picker reads English item text only (the game copies items in
  its own language).
- The picked item shows up as a `Picked: <base>` rule at the top of
  the Rules tab while you choose. **Confirm** runs Apply (and the
  in-game reload when that is on); **Cancel** removes only that rule.
  The item text stays on your clipboard.
- An item copied earlier or from another tool opens in the picker
  with `Ctrl+V` in the FF window.
- Config tab **Overlay** section: a **Pick item** row to set your own
  pick hotkey; **Reset to defaults** restores both hotkeys.
- Item icons from the game ship beside `ff.exe` in the installer and
  the zip.

### Changed

- FF starts in the system tray instead of opening its window. When
  the game is running, a small popup says FF is running and names
  the key that opens it; it fades out on its own, or right-click it.
- The tray icon tooltip names both hotkeys.

## [0.7.2] - 2026-10-24

**Small UI Improvements** — alpha style colours, custom style
detection, overlay hotkey configuration, drag-and-drop reordering,
game art on section headers and search boxes.

### Added

- Alpha for style colours: the Config tab's colour picker has an Alpha
  slider for Text, Border and Background, and the previews show a
  translucent colour as it will look in game.
- **Auto Detect**: turns the styling already in your rules into named
  styles (`Custom Style 1`, ...) and tags the rules with them. Apply
  saves it, Revert undoes it.
- Config tab **Overlay** section: set your own show / hide hotkey
  (default `Ctrl+Shift+Z`), active right after Apply.
- Drag-and-drop reordering for rules and custom styles, by the handle
  at the right of each row; the list scrolls when you drag near its
  top or bottom.

### Changed

- Economy rule names state their tier's price range, such as `S tier
  Currency >= 30 chaos` or `E tier Essences < 2 chaos`. The first
  Apply updates their names.
- Updated art for section headers and search boxes.

### Removed

- The up / down arrows on rules and custom styles, replaced by the
  drag handle. Section headers keep theirs.
- The "moved across Continue" flag on moved rules.

### Fixed

- The refresh buttons beside the Config tab's filter list and the
  Economy tab's league list sat slightly off-centre.

## [0.7.1] - 2026-10-19

### Changed

- `ff.exe` links the C runtime statically, so it no longer needs the
  Visual C++ Redistributable (`VCRUNTIME140.dll`) installed.

## [0.7.0] - 2026-10-18

**Initial Public Release and Strictness Selector** — FerrisFilter
ships as a Windows installer and a portable zip, keeps its files in
per-user folders, finds your game folder by itself, gains a one-click
strictness selector and a league picker, and can check for updates.

### Added

- Windows installer (per user, no admin, Start menu entry, an
  uninstaller that keeps your settings; installing over a running `ff`
  closes it first) and a portable zip, with `SHA256SUMS.txt`, on
  GitHub Releases.
- Config tab **Game folder** row: found from your Documents folder
  (OneDrive and localized names included), **Browse** to pick another,
  remembered, and a refresh button that re-lists filters and sounds.
- **Strictness** row on the Styles section: six levels (Flat Broke to
  Div Farmer) that hide the lower tier styles in one click; **Custom**
  when the S-F visibility is mixed.
- **Reset to defaults** for styles and for tiers.
- Economy tab **League** picker filled from poe.ninja (with a refresh
  button, remembered, and a warning when the league has ended) and a
  **Live / Fallback** price source switch.
- About tab **Check for updates**: manual only, hash-verified
  download, installed through the normal Quit.
- Ferris icon and version info on `ff.exe`.

### Changed

- Settings, styles, tiers and synced prices now live in
  `%APPDATA%\FerrisFilter`, created on the first save. The defaults,
  fallback prices and class catalog are built into the exe, so a fresh
  install needs no files. Old files are not migrated.
- `ff-cli apply` and `install` follow the saved game folder and filter
  instead of a fixed OneDrive path.
- The built-in styles are now S-F, `unchanged` and
  `hidden`. `Recycle`, `kite` and `exceptional` no longer ship; rules
  still using them show "unknown style" until re-styled.
- The league is chosen on the Economy tab instead of being pinned in
  the code.
- The About tab shows the version from the git tag (`0.7.0`, or
  `0.7.0-dev` for unreleased builds) and links to the repository the
  build was cloned from; the poe.ninja user agent carries the same
  version and repository.
- FerrisFilter is licensed under GPL-3.0-or-later (`LICENSE`),
  including the custom art in `assets/custom/`; the other files in
  `assets/` keep their own terms, listed in `assets/README.md`
  (renamed from `ASSETS.md`).

### Fixed

- Hovering a minimap icon in the style editor (Config tab and Custom
  rules) showed its tooltip twice.

[Unreleased]: https://github.com/Jonathas-Conceicao/ferris-filter/compare/v0.8.1...HEAD
[0.8.1]: https://github.com/Jonathas-Conceicao/ferris-filter/releases/tag/v0.8.1
[0.8.0]: https://github.com/Jonathas-Conceicao/ferris-filter/releases/tag/v0.8.0
[0.7.2]: https://github.com/Jonathas-Conceicao/ferris-filter/releases/tag/v0.7.2
[0.7.1]: https://github.com/Jonathas-Conceicao/ferris-filter/releases/tag/v0.7.1
[0.7.0]: https://github.com/Jonathas-Conceicao/ferris-filter/releases/tag/v0.7.0
