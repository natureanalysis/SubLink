//! 「文件夹模式」前后端接缝必须对得上。
//!
//! 这个模式只登记一个已有文件夹作为清理目标：不建链接、不搬数据、不改系统设置。
//! 前端需要把该模式列进「重定向方式」下拉，并允许目标子路径为空（文件夹模式
//! 没有「目标根 + 子路径」）。
//!
//! 字段名 / 文案键对不上时界面不会报错，只会出现"选了模式却保存不了"或
//! "选项永远不出现"这类难查的问题，所以用契约测试钉住。

use std::fs;
use std::path::PathBuf;

fn ui_file(name: &str) -> String {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("ui");
    p.push(name);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("读 {}: {e}", p.display()))
}

fn core_src(name: &str) -> String {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.pop();
    p.push("sl-core");
    p.push("src");
    for seg in name.split('/') {
        p.push(seg);
    }
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("读 {}: {e}", p.display()))
}

#[test]
fn backend_defines_the_folder_redirect_mode() {
    let model = core_src("store/model.rs");
    assert!(
        model.contains("pub const REDIRECT_MODE_FOLDER: &str = \"folder\""),
        "后端必须定义 folder 重定向方式常量"
    );
    let schema = core_src("store/schema.sql");
    assert!(
        schema.contains("CHECK (redirect_mode IN ('link', 'setting', 'folder'))"),
        "新库 schema 必须放行 folder"
    );
}

#[test]
fn frontend_offers_folder_mode() {
    let js = ui_file("app.js");
    assert!(
        js.contains("modePairs.push(['folder', t('inline.mode_folder')]);"),
        "「重定向方式」下拉必须始终提供 folder 选项"
    );
    assert!(
        js.contains("if (mode.value === 'folder')"),
        "模式编辑器需要处理 folder 分支"
    );
}

#[test]
fn frontend_skips_target_subpath_for_folder_mode() {
    let js = ui_file("app.js");
    assert!(
        js.contains("form.redirect_mode !== 'folder' && !form.target_subpath"),
        "folder 模式没有目标子路径，校验必须放行空值"
    );
}

#[test]
fn frontend_renders_folder_badge_and_target_placeholder() {
    let js = ui_file("app.js");
    assert!(js.contains("t('badge.folder')"), "列表必须显示文件夹模式徽标");
    assert!(
        js.contains("r.redirect_mode === 'folder'"),
        "列表渲染必须识别 folder 模式"
    );
}

#[test]
fn both_locales_define_the_folder_keys() {
    let js = ui_file("i18n.js");
    for key in [
        "badge.folder",
        "inline.mode_folder",
        "inline.folder_hint",
        "inline.folder_path_ph",
        "mock.state.folder_ok",
        "mock.state.folder_empty",
    ] {
        let hits = js.matches(&format!("'{key}'")).count();
        assert_eq!(hits, 2, "{key} 应在中英文各出现一次，实得 {hits} 次");
    }
}

#[test]
fn mock_backend_understands_folder_mode() {
    let js = ui_file("app.js");
    assert!(
        js.contains("added.redirect_mode === 'folder'"),
        "mock 后端也要按 folder 模式更新显示字段"
    );
}