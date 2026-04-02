use crate::bw::types::{Folder, VaultItem};

#[derive(Debug, Clone)]
pub enum Message {
    // Auth
    UnlockAttempt(String),               // password field updated (keypress)
    UnlockSubmit,                        // Enter pressed — trigger actual bw unlock
    UnlockSuccess(String),               // session token received
    UnlockError(String),                 // unlock failed

    // Auth (login mode)
    LoginServerChanged(String),          // server field keypress
    LoginEmailChanged(String),           // email field keypress
    ToggleRememberMe,                    // Space toggles the Remember Me checkbox
    LoginSubmit,                         // Enter pressed in login mode
    LoginSuccess(String),                // bw login succeeded — carries session token
    LoginError(String),                  // bw login failed
    UnlockFocusField(usize),             // Tab: 0=server, 1=email, 2=password, 3=remember_me

    // Vault data
    ItemsLoaded(Vec<VaultItem>, Vec<Folder>),
    LoadError(String),

    // Navigation
    SelectFolder(Option<String>),        // None = "All Items"
    ToggleFolderExpand(String),          // fold/unfold a folder in the tree
    SelectItem(Option<String>),          // item id
    NextItem,
    PrevItem,
    NextFolder,
    PrevFolder,
    FocusPane(Pane),

    // Search
    SearchActivate,                      // '/' pressed — enter search mode
    SearchQueryChanged(String),
    SearchCommit,                        // Enter/Tab in search — exit mode, keep query, focus Items
    SearchClear,                         // Esc in search mode — exit and clear query

    // Detail view
    ToggleDetailReveal,                  // 'v' — show/hide password in detail pane
    DetailScrollDown,                    // Down in detail pane
    DetailScrollUp,                      // Up in detail pane

    // Edit/Create
    OpenCreate,
    OpenEdit(String),                    // item id
    EditFieldChanged(usize, String),     // field index, new value
    EditFieldFocus(usize),               // move cursor to field by index
    ToggleFieldReveal(usize),
    AddCustomField,
    RemoveCustomField(usize),
    MoveCustomFieldUp(usize),
    MoveCustomFieldDown(usize),
    SaveItem,
    SaveComplete(VaultItem),
    SaveError(String),
    DeleteItem(String),
    DeleteConfirm(String),
    DeleteComplete(String),              // deleted item id
    DeleteError(String),
    DeleteCancel,                           // user dismissed delete confirmation
    CancelEdit,

    // Clipboard
    CopyPassword(String),
    CopyUsername(String),
    ClipboardError(String),
    ClearClipboard,

    // UI state
    ToggleFolderOverlay,                 // Medium layout: show/hide folder overlay
    Resize(u16, u16),
    StatusClear,

    // App lifecycle
    Refresh,                             // reload items from bw
    AutoLock,
    QuitRequest,                         // show quit confirmation modal
    QuitConfirm,                         // user confirmed quit
    QuitCancel,                          // user dismissed quit modal
    Quit,                                // internal: immediately quit (e.g. auto-lock timeout, legacy)
    ToggleKeybindings,                   // Ctrl+K — show/hide keybindings modal
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pane {
    Folders,
    Items,
    Detail,
}
