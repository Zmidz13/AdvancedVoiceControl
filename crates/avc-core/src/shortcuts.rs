//! Closed catalogue shared by the local parser, command library and AI prompt.
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    System,
    Browser,
    Explorer,
    Focused,
    Sensitive,
    Word,
    Excel,
    PowerPoint,
}

macro_rules! shortcuts {
    ($($id:ident: $scope:ident => $name:literal),+ $(,)?)=>{
        #[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
        pub enum Shortcut { $(#[serde(rename=$name)] $id),+ }
        impl Shortcut {
            pub const ALL:&'static[Self]=&[$(Self::$id),+];
            pub fn scope(self)->Scope{match self{$(Self::$id=>Scope::$scope),+}}
            pub fn name(self)->&'static str{match self{$(Self::$id=>$name),+}}
        }
    }
}
shortcuts! {
    AlignLeft: Word => "align_left",
    AlignRight: Word => "align_right",
    Center: Word => "center",
    Justify: Word => "justify",
    HeadingOne: Word => "heading_one",
    HeadingTwo: Word => "heading_two",
    HeadingThree: Word => "heading_three",
    BulletList: Word => "bullet_list",
    SpellCheck: Word => "spell_check",
    WordCount: Word => "word_count",
    NewPage: Word => "new_page",
    LargerFont: Word => "larger_font",
    SmallerFont: Word => "smaller_font",
    ReplaceDialog: Word => "replace_dialog",
    NewSheet: Excel => "new_sheet",
    Filter: Excel => "filter",
    AutoSum: Excel => "auto_sum",
    CreateChart: Excel => "create_chart",
    GoToCell: Excel => "go_to_cell",
    CellFormat: Excel => "cell_format",
    NewSlide: PowerPoint => "new_slide",
    DuplicateSlide: PowerPoint => "duplicate_slide",
    StartSlides: PowerPoint => "start_slides",
    PresentCurrent: PowerPoint => "present_current",
    NextSlide: PowerPoint => "next_slide",
    PreviousSlide: PowerPoint => "previous_slide",
    EndSlides: PowerPoint => "end_slides",
    ShowDesktop: System => "show_desktop",
    TaskManager: System => "task_manager",
    Settings: System => "settings",
    ClipboardHistory: System => "clipboard_history",
    NewDesktop: System => "new_desktop",
    NextDesktop: System => "next_desktop",
    PreviousDesktop: System => "previous_desktop",
    NextWindow: System => "next_window",
    PreviousWindow: System => "previous_window",
    OpenExplorer: System => "open_explorer",
    SnippingTool: System => "snipping_tool",
    Screenshot: System => "screenshot",
    PlayPause: System => "play_pause",
    NextTrack: System => "next_track",
    PreviousTrack: System => "previous_track",
    StopMedia: System => "stop_media",
    ReopenTab: Browser => "reopen_tab",
    Back: Browser => "back",
    Forward: Browser => "forward",
    Refresh: Browser => "refresh",
    PageTop: Browser => "page_top",
    PageBottom: Browser => "page_bottom",
    Bookmark: Browser => "bookmark",
    Downloads: Browser => "downloads",
    History: Browser => "history",
    Fullscreen: Browser => "fullscreen",
    ZoomReset: Browser => "zoom_reset",
    PrivateWindow: Browser => "private_window",
    AddressBar: Browser => "address_bar",
    ZoomIn: Focused => "zoom_in",
    ZoomOut: Focused => "zoom_out",
    Copy: Focused => "copy",
    SelectAll: Focused => "select_all",
    Find: Focused => "find",
    Escape: Focused => "escape",
    Tab: Focused => "tab",
    Save: Focused => "save",
    NewDocument: Focused => "new_document",
    Bold: Focused => "bold",
    Italic: Focused => "italic",
    Underline: Focused => "underline",
    PrintDialog: Focused => "print_dialog",
    Properties: Explorer => "properties",
    Rename: Explorer => "rename",
    NewFolder: Explorer => "new_folder",
    SearchFiles: Explorer => "search_files",
    Undo: Sensitive => "undo",
    Redo: Sensitive => "redo",
    Cut: Sensitive => "cut",
    Paste: Sensitive => "paste",
    Enter: Sensitive => "enter",
    Delete: Sensitive => "delete",
}

const TABLE: &str = include_str!("shortcuts.tsv");
pub fn examples(column: usize) -> impl Iterator<Item = (&'static str, &'static str)> {
    TABLE.lines().filter_map(move |line| {
        let mut fields = line.split('\t').skip(1);
        Some((fields.next()?, fields.nth(column)?))
    })
}
pub fn parse(input: &str) -> Option<Shortcut> {
    use std::{collections::HashMap, sync::LazyLock};
    static LOOKUP: LazyLock<HashMap<String, Shortcut>> = LazyLock::new(|| {
        let mut index = HashMap::new();
        for (row, key) in TABLE.lines().zip(Shortcut::ALL) {
            for alias in row
                .split('\t')
                .skip(2)
                .flat_map(|group| group.split(';'))
                .filter(|a| *a != "-")
            {
                index.insert(crate::normalize_command(alias), *key);
            }
        }
        index
    });
    LOOKUP.get(input).copied()
}
#[test]
fn catalogue_agrees_with_actions() {
    assert_eq!(TABLE.lines().count(), Shortcut::ALL.len());
    for (row, shortcut) in TABLE.lines().zip(Shortcut::ALL) {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 6);
        assert_eq!(fields[0], shortcut.name());
        for v in &fields[2..5] {
            assert_eq!(parse(&crate::normalize_command(v)), Some(*shortcut));
        }
    }
}
