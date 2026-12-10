//! Renders `roadmap.toml` into `ROADMAP.md` and the light and dark roadmap
//! images shown in the README.

use std::fmt::Write;

use serde::Deserialize;

const REPO: &str = "https://github.com/bennymxckz/wireyard";
const BADGE: &str = "https://img.shields.io/github/milestones/progress/bennymxckz/wireyard";

const WIDTH: u32 = 840;
const HEIGHT: u32 = 196;
const MARGIN: u32 = 70;
const TRACK_Y: u32 = 36;
const FONT: &str =
    "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Noto Sans', Helvetica, Arial, sans-serif";

#[derive(Debug, Deserialize)]
pub struct Roadmap {
    next: Vec<Item>,
    release: Vec<Release>,
}

#[derive(Debug, Deserialize)]
struct Item {
    title: String,
    issue: u32,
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
    track: &'static str,
    done: &'static str,
    current: &'static str,
    planned: &'static str,
    panel: &'static str,
}

impl Theme {
    fn palette(self) -> Palette {
        match self {
            Theme::Light => Palette {
                background: "#ffffff",
                text: "#1f2328",
                muted: "#59636e",
                track: "#d1d9e0",
                done: "#1a7f37",
                current: "#9a6700",
                planned: "#818b98",
                panel: "#f6f8fa",
            },
            Theme::Dark => Palette {
                background: "#0d1117",
                text: "#f0f6fc",
                muted: "#9198a1",
                track: "#3d444d",
                done: "#3fb950",
                current: "#d29922",
                planned: "#656c76",
                panel: "#151b23",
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

        md.push_str("\n## Next up\n\n");
        for item in &self.next {
            let _ = writeln!(md, "- [{}]({REPO}/issues/{})", item.title, item.issue);
        }

        md.push_str("\n## Releases\n");
        for r in &self.release {
            let _ = write!(md, "\n### v{}: {}\n\n{}\n", r.version, r.name, r.goal);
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

        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{HEIGHT}\" \
             viewBox=\"0 0 {WIDTH} {HEIGHT}\" font-family=\"{FONT}\" role=\"img\">\n\
             <title>Wireyard roadmap</title>\n"
        );
        let mut line = |from: u32, to: u32, color: &str| {
            let _ = writeln!(
                svg,
                "<line x1=\"{from}\" y1=\"{TRACK_Y}\" x2=\"{to}\" y2=\"{TRACK_Y}\" \
                 stroke=\"{color}\" stroke-width=\"2\"/>"
            );
        };
        line(x(0), x(last), p.track);
        if reached > 0 {
            line(x(0), x(reached), p.done);
        }

        for (i, r) in self.release.iter().enumerate() {
            let cx = x(i);
            let marker = match r.status {
                Status::Done => format!("r=\"10\" fill=\"{}\"", p.done),
                Status::Current => format!(
                    "r=\"9\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\"",
                    p.background, p.current
                ),
                Status::Planned => format!(
                    "r=\"8\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"",
                    p.background, p.planned
                ),
            };
            let _ = writeln!(svg, "<circle cx=\"{cx}\" cy=\"{TRACK_Y}\" {marker}/>");
            let _ = writeln!(
                svg,
                "<text x=\"{cx}\" y=\"74\" text-anchor=\"middle\" font-size=\"14\" \
                 font-weight=\"600\" fill=\"{}\">v{}</text>",
                p.text,
                escape(&r.version)
            );
            let _ = writeln!(
                svg,
                "<text x=\"{cx}\" y=\"94\" text-anchor=\"middle\" font-size=\"13\" \
                 fill=\"{}\">{}</text>",
                p.text,
                escape(&r.name)
            );
            if let Some(status) = r.status_text() {
                let _ = writeln!(
                    svg,
                    "<text x=\"{cx}\" y=\"112\" text-anchor=\"middle\" font-size=\"12\" \
                     fill=\"{}\">{}</text>",
                    p.muted,
                    escape(&status)
                );
            }
        }

        if !self.next.is_empty() {
            let items: Vec<_> = self.next.iter().map(|i| escape(&i.title)).collect();
            let _ = write!(
                svg,
                "<rect x=\"40\" y=\"136\" width=\"{}\" height=\"40\" rx=\"8\" fill=\"{}\" \
                 stroke=\"{}\"/>\n\
                 <text x=\"58\" y=\"161\" font-size=\"12\" fill=\"{}\">Next up</text>\n\
                 <text x=\"130\" y=\"161\" font-size=\"13\" fill=\"{}\">{}</text>\n",
                WIDTH - 80,
                p.panel,
                p.track,
                p.muted,
                p.text,
                items.join(" · ")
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
            next = []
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
        assert!(svg.contains("x1=\"70\" y1=\"36\" x2=\"420\""), "{svg}");
        assert!(svg.contains(">in progress<"));
        assert!(!svg.contains("Next up"));
    }
}
