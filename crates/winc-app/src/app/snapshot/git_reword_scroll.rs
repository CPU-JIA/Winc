//! 提交说明对话框的滚动测试。

use std::process::Command;

use super::*;
use crate::app::git::form::FormKind;
use crate::app::git::rebase::RebaseMode;

/// 改写和压缩提交时，滚轮可以从长说明的末尾回到开头。
#[test]
fn long_rebase_messages_scroll_under_the_pointer() {
    let dir = sample_folder("reword-scroll");
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.name", "Winc"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["config", "commit.gpgsign", "false"]);
    git(&["commit", "--allow-empty", "-qm", "Initial commit"]);
    let first = git(&["rev-parse", "HEAD"]);
    let message = format!(
        "Release notes\n\n{}Final note",
        "A line of the original commit description.\n".repeat(12)
    );
    git(&["commit", "--allow-empty", "-qm", &message]);
    let head = git(&["rev-parse", "HEAD"]);
    let mut app = app_with(&dir, false);
    app.settings_toggle(Setting::GitModule);

    for (mode, shot) in [
        (RebaseMode::Reword, "reword-after-wheel-up"),
        (RebaseMode::Squash(2), "squash-after-wheel-up"),
    ] {
        match mode {
            RebaseMode::Reword => app.start_reword(head.clone()),
            RebaseMode::Squash(_) => {
                app.start_squash_commits(vec![head.clone(), first.clone()]);
            }
            RebaseMode::Rebase => unreachable!(),
        }
        paint(&mut app);
        let dialog = app.overlays.form_dialog.as_ref().unwrap();
        assert!(matches!(&dialog.kind, FormKind::Rebase(form) if form.mode == mode));
        let bottom = dialog.name.view.scroll;
        let caret = dialog.name.caret();
        assert!(bottom > 0.0);

        let layout = app.dialog_layout();
        app.on_mouse_move(layout.header.x + 1.0, layout.header.y + 1.0);
        app.on_wheel(MouseScrollDelta::LineDelta(0.0, 20.0));
        paint(&mut app);
        assert_eq!(
            app.overlays.form_dialog.as_ref().unwrap().name.view.scroll,
            bottom
        );

        app.on_mouse_move(layout.branch.x + 10.0, layout.branch.y + 10.0);
        app.on_wheel(MouseScrollDelta::LineDelta(0.0, 20.0));
        shoot_if_asked(&mut app, shot);
        let field = &app.overlays.form_dialog.as_ref().unwrap().name;
        assert_eq!(field.view.scroll, 0.0);
        assert_eq!(field.caret(), caret);
        assert!(field.text().contains(&message));

        app.on_wheel(MouseScrollDelta::LineDelta(0.0, -20.0));
        paint(&mut app);
        assert_eq!(
            app.overlays.form_dialog.as_ref().unwrap().name.view.scroll,
            bottom
        );
        app.close_form_dialog();
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
