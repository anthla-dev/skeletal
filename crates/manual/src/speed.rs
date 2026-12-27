use common::limits::LIMITS;
use common::number::show_one_decimal;

use crate::html::escape;

struct Timing {
    label: String,
    native_ms: u32,
    browser_ms: u32,
}

impl Timing {
    fn read(line: &str) -> Option<Self> {
        let mut parts = line.splitn(3, " ms ").map(str::trim);
        let (_, native_ms) = parts.next()?.split_once(' ')?;
        let native_ms = native_ms.trim().parse().ok()?;
        Some(Self { native_ms, browser_ms: parts.next()?.parse().ok()?, label: escape(parts.next()?) })
    }

    fn ratio(&self) -> f64 {
        f64::from(self.browser_ms) / f64::from(self.native_ms)
    }

    fn times(&self) -> String {
        format!("{}×", show_one_decimal(self.ratio()))
    }

    fn bar(&self) -> String {
        let Self { label, native_ms, browser_ms } = self;
        let (end, times) = (at(self.ratio()), self.times());
        format!(
            r#"<div class="speed-row"><span class="speed-label">{label}</span><span class="speed-track"><span class="speed-bar" style="width: {end}"></span><span class="speed-value" style="left: {end}">{times}</span><span class="speed-detail"><b>{browser_ms} ms</b> in Skeletal, <b>{native_ms} ms</b> with g++</span></span></div>
"#
        )
    }

    fn row(&self) -> String {
        let Self { label, native_ms, browser_ms } = self;
        let times = self.times();
        format!(
            "<tr><th scope=\"row\">{label}</th><td>{native_ms} ms</td><td>{browser_ms} ms</td><td>{times}</td></tr>\n"
        )
    }
}

fn at(times: f64) -> String {
    format!("{:.3}%", times / (f64::from(LIMITS.time_allowance) * 1.12) * 100.0)
}

fn tick(times: u32) -> String {
    let label = if times == 0 { "0".into() } else { format!("{times}×") };
    format!(r#"<span style="left: {}">{label}</span>"#, at(times.into()))
}

fn timings(text: &str) -> Result<Vec<Timing>, String> {
    let read = |line| Timing::read(line).ok_or_else(|| format!("not a program with two times and a name: {line}"));
    let mut timings: Vec<_> = text.lines().map(read).collect::<Result<_, _>>()?;
    timings.sort_by(|a, b| b.ratio().total_cmp(&a.ratio()));
    Ok(timings)
}

pub(crate) fn chart(text: &str) -> Result<String, String> {
    let timings = timings(text)?;
    let (Some(slowest), Some(fastest)) = (timings.first(), timings.last()) else {
        return Err("the chart has no programs".into());
    };
    let count = timings.len();
    let range = format!("from {} ({}) to {} ({})", fastest.times(), fastest.label, slowest.times(), slowest.label);
    let allowance = at(LIMITS.time_allowance.into());
    let ticks: String = (0..=LIMITS.time_allowance).map(tick).collect();
    let bars: String = timings.iter().map(Timing::bar).collect();
    let rows: String = timings.iter().map(Timing::row).collect();
    Ok(format!(
        r#"<figure class="docs-chart">
<figcaption><b>Time in Skeletal, compared with g++ -O2 on the same computer</b><span>{count} typical contest programs. Shorter is faster.</span></figcaption>
<div role="img" aria-label="Bar chart of {count} programs, {range}. Show the times, below, has every value."><div class="speed-plot">
<div class="speed-grid">{ticks}<span class="speed-line" style="left: {native}"><i>as fast as g++</i></span><span class="speed-line" style="left: {allowance}"><i>allowance</i></span></div>
{bars}</div></div>
<details><summary>Show the times</summary><div class="docs-table"><table>
<thead><tr><th scope="col">Program</th><th scope="col">g++ -O2</th><th scope="col">Skeletal</th><th scope="col">Compared</th></tr></thead>
<tbody>
{rows}</tbody>
</table></div></details>
</figure>
"#,
        native = at(1.0),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::{fs, path::Path};

    #[test]
    fn the_chart_has_every_program_of_the_benchmark_each_within_the_time_allowance() {
        let manual = include_str!("../../../docs/manual.md");
        let (_, chart) = manual.split_once("```speed-chart\n").unwrap();
        let (chart, _) = chart.split_once("```").unwrap();
        let shown: BTreeSet<_> = chart.lines().filter_map(|line| Some(line.split_once(' ')?.0.to_owned())).collect();
        let programs = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bench/programs")).unwrap();
        let name = |path: &Path| path.file_stem().unwrap().to_str().unwrap().to_owned();
        assert_eq!(shown, programs.map(|entry| name(&entry.unwrap().path())).collect());
        let slowest = timings(chart).unwrap().first().map(Timing::ratio);
        assert!(slowest.is_some_and(|ratio| ratio <= LIMITS.time_allowance.into()), "{slowest:?}");
    }

    #[test]
    fn the_slowest_program_comes_first_and_the_scale_ends_past_the_allowance() {
        let html = chart("quick  100 ms  90 ms  Quick\nslow  50 ms  84 ms  Slow & steady\n").unwrap();
        let rows: Vec<_> = html.split("speed-label\">").skip(1).map(|row| row.split('<').next().unwrap()).collect();
        assert_eq!(rows, ["Slow &amp; steady", "Quick"]);
        assert!(html.contains("Bar chart of 2 programs, from 0.9× (Quick) to 1.7× (Slow &amp; steady)."));
        assert!(html.contains(r#"<span class="speed-bar" style="width: 50.000%">"#));
        assert!(html.contains("<td>50 ms</td><td>84 ms</td><td>1.7×</td>"));
    }

    #[test]
    fn a_line_that_is_not_a_timing_is_an_error() {
        assert!(chart("").is_err());
        assert_eq!(chart("sums  5 ms").unwrap_err(), "not a program with two times and a name: sums  5 ms");
        assert!(chart("sums  fast ms  8 ms  Sums").is_err());
    }
}
