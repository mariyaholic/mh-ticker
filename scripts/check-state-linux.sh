#!/usr/bin/env bash
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
d=$(mktemp -d /tmp/mh-ticker-logic.XXXXXX)
trap 'rm -rf "$d"' EXIT
# Build the pure modules with the project's locked dependencies.
# The harness provides the config Row shape and uses portable helpers from mixed modules.
cp "$repo/Cargo.toml" "$repo/Cargo.lock" "$d/"
python3 - "$repo" "$d" <<'PY'
import pathlib
import re
import sys

repo, d = map(pathlib.Path, sys.argv[1:])
manifest = d / 'Cargo.toml'
manifest.write_text(manifest.read_text().replace('path = "src/lib.rs"', 'path = "harness.rs"'))
src = repo / 'src'
pure_modules = (
    'spoken', 'typed', 'contrast', 'updown', 'zoom', 'motion', 'menu_commands',
    'workspace', 'model', 'webhook_host', 'chartview', 'hotkey', 'update',
    'autostart', 'ranges', 'keys', 'meter', 'probe', 'report', 'governor',
    'pins', 'undo', 'find',
)
modules = '\n'.join(f'#[path = "{src.as_posix()}/{name}.rs"] mod {name};' for name in pure_modules)

# Pull in the production helpers used by probe, chartview and model tests.
def rust_functions(file, *names):
    source = (src / file).read_text(encoding='utf-8')
    functions = []
    for name in names:
        match = re.search(rf'^(?:pub )?fn {name}\(.*?^}}$', source, re.M | re.S)
        if match is None:
            raise ValueError(f'Could not find {name} in {file}')
        functions.append(match.group())
    return '\n'.join(functions)

series_cap = next(
    line for line in (src / 'source.rs').read_text(encoding='utf-8').splitlines()
    if line.startswith('const SERIES_BARS:')
)
(d / 'harness.rs').write_text('''#![allow(dead_code)]
mod config {
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Row { pub symbol: String, pub label: String, pub name: String, pub digits: u32, pub strip: bool }
    pub fn default_rows() -> Vec<Row> { vec![Row { symbol: "@GC.1".into(), label: "Gold".into(), digits: 2, ..Row::default() }] }
}
mod alerts {
    pub fn hhmm(minute: u16) -> String {
        let m = minute % 1440;
        format!("{:02}:{:02}", m / 60, m % 60)
    }

    pub fn local_hhmm(offset_at: &dyn Fn(f64) -> i32, now_utc: f64, at: f64) -> String {
        let t = if at.is_finite() { at } else { now_utc };
        let t = if t.is_finite() { t.clamp(-1e12, 1e12) } else { 0.0 };
        let local = ((t + offset_at(t) as f64) / 60.0).floor() as i64;
        hhmm(local.rem_euclid(1440) as u16)
    }
}
''' + modules + f'''
#[cfg(feature = "ultra")]
#[path = "{src.as_posix()}/watch.rs"] mod watch;
#[cfg(not(feature = "ultra"))]
#[path = "{src.as_posix()}/watch_stub.rs"] mod watch;
#[cfg(feature = "ultra")]
#[path = "{src.as_posix()}/retry.rs"] mod retry;
mod source {{
    use crate::{{model::Bar, probe::parse_time, ranges::Series}};
    use serde_json::Value;
{series_cap}
{rust_functions('source.rs', 'quote_time', 'written_in_weekend_break', 'number', 'parse_series')}
}}
mod theme {{
    use crate::model::{{Calm, Link}};
{rust_functions('theme.rs', 'link_name', 'calm_name')}
}}
''', encoding='utf-8')
PY
cargo test --locked --manifest-path "$d/Cargo.toml" --lib
cargo test --locked --manifest-path "$d/Cargo.toml" --lib --no-default-features
