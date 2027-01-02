pub mod access;
pub mod asks;
pub mod assistant;
pub mod requests;
pub mod keys;
pub mod names;
pub mod outgoing;
pub mod care;
pub mod diff;
pub mod proposals;
pub mod mcp;
pub mod guide;
pub mod similar;
pub mod naming;
pub mod store;
pub mod query;
pub mod session;
pub mod settings;
pub mod i18n;
pub mod fonts;
pub mod bookmarks;
pub mod picker;
pub mod ui;
pub mod markdown;
pub mod links;
pub mod tasks;
pub mod listing;
pub mod html;
pub mod mermaid;
pub mod search;
pub mod cli;
pub mod folder;
pub mod templates;
pub mod attachments;
pub mod resources;
pub mod opener;
pub mod backup;
pub mod import;
pub mod instance;
pub mod raise;
pub mod redact;
pub mod repos;
pub mod edit;
pub mod format;
pub mod drafts;
pub mod highlight;
pub mod fuzzy;
pub mod run;
pub mod git;
pub mod transfer;
pub mod mdzip;
pub mod problem;
pub mod meaning;
pub mod metadata;
#[cfg(test)]
mod contract;
pub mod dictionary;
pub mod searches;
pub mod runbook;
pub mod omarchy;
pub mod appearance;
pub mod layout;
#[cfg(target_os = "linux")]
pub mod desktop;
#[cfg(target_os = "linux")]
pub mod dragout;
#[cfg(windows)]
pub mod register;

/// True when a read-only folder really refuses writes. Root ignores the mode, so tests that need it skip there.
#[cfg(all(test, unix))]
pub fn read_only_works(dir: &std::path::Path) -> bool {
    let probe = dir.join(".probe");
    let refused = std::fs::write(&probe, "").is_err();
    let _ = std::fs::remove_file(&probe);
    if !refused {
        eprintln!("skipped: read-only folders are writable here, as for root");
    }
    refused
}
