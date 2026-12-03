//! The sessions of the UI in zellij tabs (SUA-10, SUE-4, ADR 0031): one tab per session, found by its name and the
//! command of its pane.

use std::path::Path;

use serde_json::Value;

use super::{failed, Sessions};
use crate::source::{self, array, string, Session};

/// The zellij tabs of the session the UI runs in.
pub struct Tabs;

impl Sessions for Tabs {
    fn available(&self, action: &str) -> Result<(), String> {
        if in_zellij() {
            Ok(())
        } else {
            Err(needs_zellij(action))
        }
    }

    fn running(&self, dir: &Path, _: &Path, name: &str, message: &str) -> Result<bool, String> {
        let args = ["action", "list-panes", "--json", "--all"];
        let Ok((out, _, 0)) = crate::zellij::run("zellij action list-panes", &args, dir) else {
            return Ok(false);
        };
        let command = format!("claude {message}");
        let panes = serde_json::from_str::<Value>(out.trim()).unwrap_or_default();
        Ok(source::array(&panes).iter().any(|p| {
            p["is_plugin"] == false
                && p["tab_name"] == name
                && p["terminal_command"] == command.as_str()
                && p["exited"] != true
        }))
    }

    fn busy(&self, _: &str, tab: &str) -> String {
        tab.to_string()
    }

    fn open(&self, dir: &Path, cwd: &str, name: &str, message: &str) -> Result<(), String> {
        let call = "zellij action new-tab";
        let args = [
            "action", "new-tab", "--cwd", cwd, "--name", name, "--", "claude", message,
        ];
        let (_, err, code) = crate::zellij::run(call, &args, dir)?;
        if code != 0 {
            return Err(source::failure(call, code, &err));
        }
        Ok(())
    }

    fn end(
        &self,
        dir: &Path,
        _: &Path,
        stem: &str,
        _: Option<&Session>,
    ) -> Result<(Vec<String>, bool), String> {
        if !in_zellij() {
            return Ok((Vec::new(), false));
        }
        // closing a tab signals its process (SUE-4)
        close_panes(dir, stem).map(|closed| {
            let signalled = !closed.is_empty();
            (closed, signalled)
        })
    }

    fn tabs(&self, dir: &Path) -> Vec<String> {
        if !in_zellij() {
            return Vec::new();
        }
        let args = ["action", "list-tabs", "--json"];
        let Ok((out, _, 0)) = crate::zellij::run("zellij action list-tabs --json", &args, dir)
        else {
            return Vec::new();
        };
        let list = serde_json::from_str::<Value>(out.trim()).unwrap_or_default();
        array(&list)
            .iter()
            .filter_map(|t| string(&t["name"]))
            .collect()
    }
}

/// Whether the UI runs in a zellij session (SUA-1).
fn in_zellij() -> bool {
    std::env::var_os("ZELLIJ").is_some()
}

/// Why the action `action` starts nothing outside zellij (SUA-5, SUA-11, SUA-17, SUA-20, SUA-24).
fn needs_zellij(action: &str) -> String {
    format!("{action} needs zellij: run cardinal-ui in a zellij session")
}

/// The panes of the sessions of `stem` in the panes `list-panes --json` printed, its issue tab's, its review tab's
/// (SUR-4) then its merge tab's (SUM-7): the name of the tab, the tab id and the pane id, and whether it is the only terminal pane of its tab
/// (SUE-4).
fn session_panes(panes: &Value, stem: &str) -> Vec<(String, u64, u64, bool)> {
    let Some(panes) = panes.as_array() else {
        return Vec::new();
    };
    let terminal = |p: &&Value| p["is_plugin"] == false;
    let sessions = [
        (
            stem.to_string(),
            format!("claude /issue-workflow issues/{stem}.md"),
        ),
        (
            format!("review-{stem}"),
            format!("claude /review-pull-request {stem}"),
        ),
        (
            format!("merge-{stem}"),
            format!("claude /merge-pull-request {stem}"),
        ),
    ];
    sessions
        .into_iter()
        .filter_map(|(name, command)| {
            let pane = panes.iter().filter(terminal).find(|p| {
                p["tab_name"].as_str() == Some(&name)
                    && p["terminal_command"].as_str() == Some(&command)
                    && p["exited"] != true
            })?;
            let tab = pane["tab_id"].as_u64()?;
            let alone = panes
                .iter()
                .filter(terminal)
                .filter(|p| p["tab_id"].as_u64() == Some(tab))
                .count()
                == 1;
            Some((name, tab, pane["id"].as_u64()?, alone))
        })
        .collect()
}

/// Runs `zellij args` in `dir`, failing with the line of SUE-4.
fn zellij(dir: &Path, args: &[&str]) -> Result<String, String> {
    let name = format!("zellij {}", args.join(" "));
    let (out, err, code) = crate::zellij::run(&name, args, dir)?;
    if code != 0 {
        return Err(source::failure(&name, code, &err));
    }
    Ok(out)
}

/// Closes the tab, or the pane alone, of each session of `stem`: what was closed, empty when the UI opened none or
/// the panes cannot be listed (a zellij without `list-panes`), or the close that failed after those before it.
fn close_panes(dir: &Path, stem: &str) -> Result<Vec<String>, String> {
    let Ok(out) = zellij(dir, &["action", "list-panes", "--json", "--all"]) else {
        return Ok(Vec::new());
    };
    let panes = serde_json::from_str::<Value>(out.trim()).unwrap_or_default();
    let mut closed = Vec::new();
    for (name, tab, pane, alone) in session_panes(&panes, stem) {
        if alone {
            zellij(dir, &["action", "close-tab-by-id", &tab.to_string()])
                .map_err(|e| failed(&closed, e))?;
            closed.push(format!("closed tab {name}"));
        } else {
            let pane = format!("terminal_{pane}");
            zellij(dir, &["action", "close-pane", "--pane-id", &pane])
                .map_err(|e| failed(&closed, e))?;
            closed.push(format!("closed pane {pane}"));
        }
    }
    Ok(closed)
}
