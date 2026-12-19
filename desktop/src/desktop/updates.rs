use super::{El, Theme, col, glyph, hint, icons, row, text};
use crate::i18n::{self, Lang};
use semver::Version;
use std::time::Duration;

const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
}

fn newer_version(current: &str, tag: &str) -> Option<Version> {
    let installed = Version::parse(current).ok()?;
    let latest = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
    (latest.pre.is_empty() && latest.cmp_precedence(&installed).is_gt()).then_some(latest)
}

pub(super) fn check() -> anyhow::Result<Option<Version>> {
    let release: Release = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("Murmur")
        .build()?
        .get("https://api.github.com/repos/jesubohr/murmur/releases/latest")
        .send()?
        .error_for_status()?
        .json()?;
    Ok(newer_version(CURRENT, &release.tag_name))
}

pub(super) fn footer(t: &Theme, update: Option<&Version>, lang: Lang) -> El {
    let mut footer = col().w_full().gap(10.);
    if let Some(version) = update {
        let version = version.to_string();
        footer = footer.child(
            row()
                .key("download-update")
                .href("https://murmur.jesubohr.dev/download")
                .label(i18n::download_update(lang, &version))
                .focusable(true)
                .focus_ring(2., 2., t.c.accent.fg)
                .w_full()
                .center_y()
                .gap(7.)
                .padding(10.)
                .radius(9.)
                .fill(t.c.accent.bg)
                .hover_fill(t.c.accent.fg.alpha(0.2))
                .child(glyph(&icons::ARROW_DOWN, 15., t.c.accent.fg))
                .child(
                    text(i18n::update_available(lang, &version))
                        .font(t.ty.sm)
                        .color(t.c.accent.fg)
                        .shrink()
                        .wrap(),
                ),
        );
    }
    footer.child(hint(t, format!("v{CURRENT}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_stable_releases_trigger_the_banner() {
        for tag in ["v1.10.0", "1.2.4", "v2.0.0"] {
            assert!(newer_version("1.2.3", tag).is_some(), "{tag}");
        }
        for tag in ["v1.2.3", "1.2.3+build", "v1.1.9", "v2.0.0-rc.1", "invalid"] {
            assert!(newer_version("1.2.3", tag).is_none(), "{tag}");
        }
    }
}
