//! 终端现场的测试：混合标签位置、原始栏份额和连续的 shell 启动条目。

use super::*;
use winc_editor::Editor;

fn named_shell(id: u16, name: &str, share: f32) -> TermTab {
    let mut tab = TermTab::new(id, Size::default());
    tab.name = name.into();
    tab.cwd = b"/project".to_vec();
    tab.share = share;
    tab
}

fn split_session() -> TerminalSession {
    let mut app = App::for_test(Editor::default(), winc_config::Config::default());
    app.terminal.put_group(
        0,
        vec![named_shell(1, "build", 0.3), named_shell(2, "tests", 0.7)],
        1,
    );
    app.terminal.tabs.push(named_shell(3, "spare", 1.0));
    app.terminal.insert_group(1, Dock::Other);
    app.terminal.swap_group(1);
    app.terminal.put_group(
        0,
        vec![named_shell(4, "server", 0.6), named_shell(5, "logs", 0.4)],
        0,
    );
    app.terminal_session_with_tabs(&[]).unwrap()
}

#[test]
fn restored_shells_keep_their_tabs_names_shares_and_each_groups_selection() {
    let saved = split_session();
    assert_eq!(saved.active, 3);
    assert_eq!(
        saved
            .layout
            .iter()
            .map(|tab| (tab.first, tab.active, tab.selected))
            .collect::<Vec<_>>(),
        [(0, 1, true), (2, 0, false), (3, 0, true)]
    );
    let mut app = App::for_test(Editor::default(), winc_config::Config::default());
    app.terminal.insert_group(1, Dock::Other);
    let ids = [21, 22, 23, 24, 25];
    for (i, id) in ids.into_iter().enumerate() {
        app.terminal.place_tab(
            usize::from(i >= 3),
            named_shell(id, &saved.names[i], 1.0),
            None,
        );
    }
    app.terminal.restore_tab_layout(&saved.layout, &ids);
    app.terminal.focus_shell(saved.active);
    assert_eq!(app.terminal.group_at, 1);
    assert_eq!(app.terminal.tab().unwrap().id, 24);
    assert_eq!(app.terminal.group_tabs(0).len(), 2);
    assert_eq!(app.terminal.groups[0].active, 0);
    assert_eq!(app.terminal.group_tabs(0)[0].id, 22);
    assert_eq!(app.terminal_session_with_tabs(&[]).unwrap(), saved);
}

#[test]
fn editor_terminal_splits_keep_their_proportions_and_foreground_pane() {
    let mut editor = Editor::default();
    let index = editor.new_terminal("terminal");
    let document = editor.documents[index].id;
    let mut app = App::for_test(editor, winc_config::Config::default());
    let mut group = groups::TermGroup::empty(1.0);
    group.editor = Some(document);
    app.terminal.groups.push(group);
    for id in [7, 8, 9] {
        app.terminal
            .place_tab(0, named_shell(id, "shell", 1.0), None);
    }
    let layout = [TerminalTabLayout {
        first: 0,
        shares: vec![0.2, 0.5, 0.3],
        active: 1,
        selected: true,
    }];
    app.terminal.restore_tab_layout(&layout, &[7, 8, 9]);
    assert_eq!(app.terminal.tabs.len(), 1);
    let tab = app.terminal.tab().unwrap();
    assert_eq!(tab.id, 8);
    assert_eq!(tab.pane_shares(), [0.2, 0.5, 0.3]);
    assert_eq!(
        tab.split_order()
            .iter()
            .map(|pane| pane.id)
            .collect::<Vec<_>>(),
        [7, 8, 9]
    );
}

#[test]
fn excluding_a_run_configuration_keeps_the_remaining_split_and_focus() {
    let mut app = App::for_test(Editor::default(), winc_config::Config::default());
    let mut task = named_shell(2, "task", 0.5);
    task.run = Some(super::super::run::RunEntry {
        folder: PathBuf::from("/project"),
        config: winc_config::RunConfig {
            name: "task".into(),
            command: "echo task".into(),
            args: Vec::new(),
            cwd: None,
            env: Vec::new(),
        },
        detected: false,
    });
    app.terminal.put_group(
        0,
        vec![
            named_shell(1, "build", 0.2),
            task,
            named_shell(3, "logs", 0.3),
        ],
        2,
    );
    let saved = app.terminal_session_with_tabs(&[]).unwrap();
    assert_eq!(saved.names, ["build", "logs"]);
    assert_eq!(saved.active, 1);
    assert_eq!(
        saved.layout,
        [TerminalTabLayout {
            first: 0,
            shares: vec![0.2, 0.3],
            active: 1,
            selected: true
        }]
    );
}

#[test]
fn saving_without_opening_the_panel_keeps_pending_layout_and_cancels_only_closed_groups() {
    let saved = split_session();
    let mut state = winc_config::State::default();
    state.set_session(Session {
        folder: PathBuf::from("/project"),
        terminal: Some(saved.clone()),
        ..Session::default()
    });
    let state = winc_config::State::parse(&state.to_json());
    let parsed = state
        .session_for(std::path::Path::new("/project"))
        .unwrap()
        .terminal
        .as_ref()
        .unwrap();
    let config = winc_config::Config {
        terminal_enabled: Some(true),
        ..winc_config::Config::default()
    };
    let mut app = App::for_test(Editor::default(), config);
    app.restore_terminal(parsed);
    assert!(app.terminal.client.is_none());
    assert!(app.terminal.tabs.is_empty());
    assert_eq!(app.terminal_session_with_tabs(&[]).unwrap(), saved);
    app.terminal.cancel_group_wants(0);
    let remaining = app.terminal_session_with_tabs(&[]).unwrap();
    assert_eq!(remaining.names, ["server", "logs"]);
    assert_eq!(
        remaining.layout,
        [TerminalTabLayout {
            first: 0,
            ..saved.layout[2].clone()
        }]
    );
    app.terminal.cancel_group_wants(1);
    assert!(app.terminal.want_layout.is_empty());
    assert!(app.terminal_session_with_tabs(&[]).is_none());
}

/// 拆分关系必须写入现场，否则重开时两个有名称的窗格会变成独立标签。
#[test]
fn a_named_terminal_split_is_recorded_in_the_project_state() {
    let mut editor = Editor::default();
    let mut app = App::for_test(std::mem::take(&mut editor), winc_config::Config::default());
    let mut first = TermTab::new(1, Size::default());
    first.name = "build".into();
    first.share = 0.3;
    let mut second = TermTab::new(2, Size::default());
    second.name = "tests".into();
    second.share = 0.7;
    app.terminal.put_group(0, vec![first, second], 1);
    let terminal = app.terminal_session_with_tabs(&[]).unwrap();
    let mut state = winc_config::State::default();
    state.set_session(Session {
        folder: PathBuf::from("project"),
        terminal: Some(terminal),
        ..Session::default()
    });
    let json = winc_config::Json::parse(&state.to_json()).unwrap();
    let terminal = json.get("sessions").unwrap().as_array().unwrap()[0]
        .get("terminal")
        .unwrap();
    assert!(terminal.get("layout").is_some(), "{terminal:?}");
}

#[test]
fn mixed_positions_skip_ephemeral_tabs_and_shell_entries_stay_grouped() {
    let mut editor = Editor::default();
    let a = editor.open_pending(std::path::Path::new("/p/a.rs"));
    let a = editor.documents[a].id;
    editor.show_output("temporary", "output");
    let first = editor.new_terminal("first");
    let first = editor.documents[first].id;
    editor.show_output("unpersisted", "output");
    let b = editor.open_pending(std::path::Path::new("/p/b.rs"));
    let b = editor.documents[b].id;
    let second = editor.new_terminal("second");
    let second = editor.documents[second].id;
    let mut app = App::for_test(editor, winc_config::Config::default());
    let mut second_group = groups::TermGroup::empty(0.4);
    second_group.editor = Some(second);
    let mut first_group = groups::TermGroup::empty(0.7);
    first_group.editor = Some(first);
    app.terminal.groups = vec![second_group, first_group];
    app.terminal.want = vec![
        b"/p/first-one".to_vec(),
        b"/p/second".to_vec(),
        b"/p/first-two".to_vec(),
    ];
    app.terminal.want_groups = vec![1, 0, 1];
    app.terminal.want_names = vec!["one".into(), "second".into(), "two".into()];
    app.terminal.want_shells = vec![Some("sh".into()), None, Some("bash".into())];

    let saved = app.terminal_session_with_tabs(&[(a, 0), (b, 1)]).unwrap();
    assert_eq!(
        saved.tabs,
        ["/p/second", "/p/first-one", "/p/first-two"].map(PathBuf::from)
    );
    assert_eq!(saved.names, ["second", "one", "two"]);
    assert_eq!(saved.shells, ["", "sh", "bash"]);
    assert_eq!(saved.groups[0].tabs, 1);
    assert_eq!(saved.groups[1].tabs, 2);
    assert_eq!(saved.groups[0].share, 0.4);
    assert_eq!(saved.groups[1].share, 0.7);
    assert_eq!(
        saved.groups[0].editor,
        Some(TerminalEditor {
            pane: 0,
            tab: 3,
            active: true
        })
    );
    assert_eq!(
        saved.groups[1].editor,
        Some(TerminalEditor {
            pane: 0,
            tab: 1,
            active: false
        })
    );
    assert!(!saved.open);
}
