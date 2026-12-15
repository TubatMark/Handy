# Handy M4rk

A personal fork of [cjpais/Handy](https://github.com/cjpais/Handy) (MIT). Everything in
Handy's own README applies; this file lists only what differs.

## What's different

| Change                                              | Why                                                                                                                   | Where                                                                                                                       |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| App name **Handy M4rk**, bundle id `com.m4rk.handy` | Installs next to official Handy without clashing. Its data lives in `~/Library/Application Support/com.m4rk.handy/`.  | `src-tauri/tauri.conf.json`                                                                                                 |
| Self-updater always off                             | The updater would install official Handy over this fork. Update with git instead (below).                             | `M4RK_UPDATER_DISABLED` in `src-tauri/src/settings.rs`; `createUpdaterArtifacts: false` so local builds need no signing key |
| File access limited to the recordings folder        | Upstream lets the app's web view read any file on disk ([#1384](https://github.com/cjpais/Handy/issues/1384)).        | `tauri.conf.json` (empty asset scope), `src-tauri/src/managers/history.rs`                                                  |
| API keys in the macOS Keychain                      | Upstream stores them as plain text in `settings_store.json`. Keys already there move to the Keychain on first launch. | `src-tauri/src/secret_store.rs`                                                                                             |
| On-device cleanup by default (Apple Silicon)        | Post-processing is on, using Apple Intelligence, with a Wispr Flow-style **Polish** prompt selected.                  | `src-tauri/src/settings.rs`                                                                                                 |

**Two shortcuts:** your main shortcut pastes the raw transcript. **Option+Shift+Space**
pastes the polished version (Apple Intelligence, on your Mac). If Apple Intelligence is
off or unavailable, Handy pastes the raw text and shows a notice. To use a local model
instead, pick **Custom** in Settings → Post Processing (it points at Ollama on
`localhost:11434`).

**Keychain prompt:** a build you make yourself isn't signed with a stable identity, so
after a rebuild macOS may ask once whether Handy M4rk can use its saved key. Choose
**Always Allow**.

## Run it

```bash
bun install
CMAKE_POLICY_VERSION_MINIMUM=3.5 bun run tauri dev     # development
CMAKE_POLICY_VERSION_MINIMUM=3.5 bun run tauri build   # app in src-tauri/target/release/bundle/
```

## Pull in upstream Handy changes

```bash
git fetch upstream
git checkout main && git merge upstream/main && git push   # keep main = upstream
git checkout m4rk/custom && git merge main                 # bring them into your version
```

Pushing to `upstream` is disabled on purpose. Keep M4rk changes small and marked with
`Handy M4rk:` comments so merges stay easy.
