# Future Features

A backlog of potential features to implement. Pick them one by one as needed.

---

## Vault Management

- [ ] TOTP/2FA code display and copy (Bitwarden stores TOTP seeds)
- [ ] Password generator — create new passwords inline when editing
- [ ] Trash / soft-delete support (bw CLI supports `--permanent` flag)
- [ ] Bulk operations — delete or move multiple items at once
- [ ] Folder create / rename / delete from within the TUI
- [ ] Item type selector when creating new items (currently defaults to Login)
- [ ] Card and Identity field layouts in the edit form (currently just Name + Notes)
- [ ] Attachments — list and download file attachments

## UX / Navigation

- [ ] Vim-style keybindings (`j`/`k` for up/down, `gg`/`G` for top/bottom)
- [ ] Item sorting options (name, date modified, type)
- [ ] Favorites — mark items and filter by starred
- [ ] Multi-vault / organization support (Bitwarden collections)
- [ ] URL launch — open the item's URL in a browser (`o` key)
- [ ] Undo last delete (before the async delete fires)

## Search

- [ ] Search by username, URL, or notes (currently only name and folder)
- [ ] Regex or fuzzy search toggle

## Security / Auth

- [ ] FIDO2 / YubiKey unlock support (via `bw unlock --method`)
- [ ] Session timeout countdown visible in status bar
- [ ] PIN-based re-lock instead of full password re-entry
- [ ] Clipboard clear countdown visible in status bar ("Clearing in 28s…")

## Import / Export

- [ ] Export vault to encrypted JSON or CSV
- [ ] Import items from CSV

## Configuration

- [ ] Theme editor or built-in theme presets (dark, light, solarized, etc.)
- [ ] Configurable keybindings via `config.toml`
- [ ] Multi-line notes editor (currently single-line append only)

## Polish

- [ ] First-run wizard that guides `bw` CLI setup if not configured
- [ ] `--help` and `--version` CLI flags
- [ ] Man page / shell completions
- [ ] Mouse support (scroll, click to select)
