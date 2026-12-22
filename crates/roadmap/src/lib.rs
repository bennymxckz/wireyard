//! Renders `roadmap.toml` into `ROADMAP.md` and the light and dark roadmap
//! images shown in the README.

use std::fmt::Write;

use serde::Deserialize;

const REPO: &str = "https://github.com/bennymxckz/wireyard";
const BADGE: &str = "https://img.shields.io/github/milestones/progress/bennymxckz/wireyard";

const WIDTH: u32 = 840;
const HEIGHT: u32 = 112;
const LATER_HEIGHT: u32 = 64;
const MARGIN: u32 = 70;
const TRACK_Y: u32 = 26;
const FONT: &str =
    "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Noto Sans', Helvetica, Arial, sans-serif";

#[derive(Debug, Deserialize)]
pub struct Roadmap {
    release: Vec<Release>,
    later: Vec<Idea>,
}

/// Something planned for after the last release.
#[derive(Debug, Deserialize)]
struct Idea {
    name: String,
    goal: String,
}

#[derive(Debug, Deserialize)]
struct Release {
    version: String,
    name: String,
    milestone: u32,
    status: Status,
    note: Option<String>,
    goal: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Done,
    Current,
    Planned,
}

#[derive(Debug, Clone, Copy)]
pub enum Theme {
    Light,
    Dark,
}

struct Palette {
    background: &'static str,
    text: &'static str,
    muted: &'static str,
    /// The wire up to the current release.
    live: &'static str,
    /// `live`, dark enough to read as small text.
    status: &'static str,
    planned: &'static str,
    panel: &'static str,
    border: &'static str,
}

impl Theme {
    fn palette(self) -> Palette {
        match self {
            Theme::Light => Palette {
                background: "#ffffff",
                text: "#1f2328",
                muted: "#59636e",
                live: "#e39f1f",
                status: "#9a5b00",
                planned: "#a9a9b0",
                panel: "#f6f8fa",
                border: "#d1d9e0",
            },
            Theme::Dark => Palette {
                background: "#0d1117",
                text: "#f0f6fc",
                muted: "#9198a1",
                live: "#f0b33c",
                status: "#f0b33c",
                planned: "#4a4a50",
                panel: "#151b23",
                border: "#3d444d",
            },
        }
    }
}

impl Release {
    fn status_text(&self) -> Option<String> {
        let default = match self.status {
            Status::Done => Some("done"),
            Status::Current => Some("in progress"),
            Status::Planned => None,
        };
        self.note.clone().or(default.map(String::from))
    }
}

impl Roadmap {
    pub fn parse(src: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(src)
    }

    pub fn markdown(&self) -> String {
        let mut md = String::from(
            "<!-- Generated from roadmap.toml by `UPDATE_ROADMAP=1 cargo test -p roadmap`. \
             Edit that file instead. -->\n\n\
             # Roadmap\n\n\
             <picture>\n  \
             <source media=\"(prefers-color-scheme: dark)\" srcset=\".github/roadmap-dark.svg\">\n  \
             <img alt=\"Wireyard roadmap\" src=\".github/roadmap-light.svg\">\n\
             </picture>\n\n\
             | Release | Focus | Progress | Status |\n\
             | --- | --- | --- | --- |\n",
        );
        for r in &self.release {
            let progress = match r.status {
                Status::Planned => String::new(),
                _ => format!("![v{} progress]({BADGE}/{}?label=)", r.version, r.milestone),
            };
            let status = match (r.status, &r.note) {
                (Status::Done, Some(note)) => format!("Done, {note}"),
                (Status::Done, None) => "Done".into(),
                (Status::Current, _) => "In progress".into(),
                (Status::Planned, _) => "Planned".into(),
            };
            let _ = writeln!(
                md,
                "| [v{}]({REPO}/milestone/{}) | {} | {progress} | {status} |",
                r.version, r.milestone, r.name
            );
        }

        md.push_str("\n## Releases\n");
        for r in &self.release {
            let _ = write!(md, "\n### v{}: {}\n\n{}\n", r.version, r.name, r.goal);
        }
        if !self.later.is_empty() {
            md.push_str("\n## Later\n");
        }
        for idea in &self.later {
            let _ = write!(md, "\n### {}\n\n{}\n", idea.name, idea.goal);
        }
        md
    }

    pub fn svg(&self, theme: Theme) -> String {
        let p = theme.palette();
        let x = |i: usize| match self.release.len() {
            1 => WIDTH / 2,
            n => MARGIN + (WIDTH - 2 * MARGIN) * i as u32 / (n as u32 - 1),
        };
        let last = self.release.len().saturating_sub(1);
        let reached = self
            .release
            .iter()
            .rposition(|r| r.status != Status::Planned)
            .unwrap_or(0);

        let height = if self.later.is_empty() {
            HEIGHT
        } else {
            HEIGHT + LATER_HEIGHT
        };
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{height}\" \
             viewBox=\"0 0 {WIDTH} {height}\" font-family=\"{FONT}\" role=\"img\">\n\
             <title>Wireyard roadmap</title>\n"
        );
        let mut line = |from: u32, to: u32, style: &str| {
            let _ = writeln!(
                svg,
                "<line x1=\"{from}\" y1=\"{TRACK_Y}\" x2=\"{to}\" y2=\"{TRACK_Y}\" {style}/>"
            );
        };
        if reached < last {
            let style = format!(
                "stroke=\"{}\" stroke-width=\"2.5\" stroke-dasharray=\"5 6\"",
                p.planned
            );
            line(x(reached), x(last), &style);
        }
        if reached > 0 {
            let style = format!("stroke=\"{}\" stroke-width=\"3\"", p.live);
            line(x(0), x(reached), &style);
        }

        for (i, r) in self.release.iter().enumerate() {
            let cx = x(i);
            let ring = |color| {
                format!(
                    "r=\"7.5\" fill=\"{}\" stroke=\"{color}\" stroke-width=\"4\"",
                    p.background
                )
            };
            let marker = match r.status {
                Status::Done => format!("r=\"9\" fill=\"{}\"", p.live),
                Status::Current => ring(p.live),
                Status::Planned => ring(p.planned),
            };
            let _ = writeln!(svg, "<circle cx=\"{cx}\" cy=\"{TRACK_Y}\" {marker}/>");
            let _ = writeln!(
                svg,
                "<text x=\"{cx}\" y=\"64\" text-anchor=\"middle\" font-size=\"15\" \
                 font-weight=\"600\" fill=\"{}\">v{}</text>",
                p.text,
                escape(&r.version)
            );
            let _ = writeln!(
                svg,
                "<text x=\"{cx}\" y=\"84\" text-anchor=\"middle\" font-size=\"13\" \
                 fill=\"{}\">{}</text>",
                p.muted,
                escape(&r.name)
            );
            if let Some(status) = r.status_text() {
                let _ = writeln!(
                    svg,
                    "<text x=\"{cx}\" y=\"103\" text-anchor=\"middle\" font-size=\"12\" \
                     fill=\"{}\">{}</text>",
                    p.status,
                    escape(&status)
                );
            }
        }

        if !self.later.is_empty() {
            let ideas: Vec<_> = self.later.iter().map(|i| escape(&i.name)).collect();
            let _ = write!(
                svg,
                "<rect x=\"40\" y=\"124\" width=\"{}\" height=\"40\" rx=\"8\" fill=\"{}\" \
                 stroke=\"{}\"/>\n\
                 <text x=\"58\" y=\"149\" font-size=\"12\" fill=\"{}\">Later</text>\n\
                 <text x=\"130\" y=\"149\" font-size=\"13\" fill=\"{}\">{}</text>\n",
                WIDTH - 80,
                p.panel,
                p.border,
                p.muted,
                p.text,
                ideas.join(" · ")
            );
        }
        svg.push_str("</svg>\n");
        svg
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    /// Run with `UPDATE_ROADMAP=1` to rewrite the files after editing roadmap.toml.
    #[test]
    fn generated_files_match_roadmap_toml() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let roadmap = Roadmap::parse(&fs::read_to_string(root.join("roadmap.toml")).unwrap())
            .unwrap_or_else(|e| panic!("roadmap.toml: {e}"));
        let files = [
            ("ROADMAP.md", roadmap.markdown()),
            (".github/roadmap-light.svg", roadmap.svg(Theme::Light)),
            (".github/roadmap-dark.svg", roadmap.svg(Theme::Dark)),
        ];
        let update = std::env::var_os("UPDATE_ROADMAP").is_some();
        for (path, contents) in files {
            let path = root.join(path);
            if update {
                fs::write(&path, contents).unwrap();
                continue;
            }
            let current = fs::read_to_string(&path)
                .unwrap_or_default()
                .replace("\r\n", "\n");
            assert!(
                current == contents,
                "{} is out of date; run `UPDATE_ROADMAP=1 cargo test -p roadmap`",
                path.display()
            );
        }
    }

    #[test]
    fn the_track_is_filled_up_to_the_current_release() {
        let roadmap = Roadmap::parse(
            r#"
            later = []
            [[release]]
            version = "0.1"
            name = "One"
            milestone = 1
            status = "done"
            goal = ""
            [[release]]
            version = "0.2"
            name = "Two"
            milestone = 2
            status = "current"
            goal = ""
            [[release]]
            version = "0.3"
            name = "Three"
            milestone = 3
            status = "planned"
            goal = ""
            "#,
        )
        .unwrap();
        let svg = roadmap.svg(Theme::Light);
        assert!(svg.contains("x1=\"70\" y1=\"26\" x2=\"420\""), "{svg}");
        assert!(svg.contains(">in progress<"));
        assert!(!svg.contains("Later"));
    }
}
