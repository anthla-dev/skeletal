use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

const GAP: f64 = 4.0;
const OUTER: f64 = 4.0;
const STRIP: f64 = 44.0;
const HEAD: f64 = 34.0;
const TITLE_BAR: f64 = 35.0;
const EDITOR_TABS: f64 = 28.0;
const SIDE_LEAST: f64 = 220.0;
const PANEL_LEAST: f64 = 120.0;
const EDITOR_LEAST: (f64, f64) = (320.0, 160.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Panel {
    Files,
    Cases,
    Output,
    Terminal,
}

impl Panel {
    pub(crate) const ALL: [Self; 4] = [Self::Files, Self::Cases, Self::Output, Self::Terminal];

    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Cases => "cases",
            Self::Output => "output",
            Self::Terminal => "terminal",
        }
    }

    pub(crate) const fn title(self) -> &'static str {
        match self {
            Self::Files => "Explorer",
            Self::Cases => "Test cases",
            Self::Output => "Output",
            Self::Terminal => "Terminal",
        }
    }

    const fn home(self) -> Edge {
        match self {
            Self::Files => Edge::Left,
            Self::Cases => Edge::Right,
            Self::Output | Self::Terminal => Edge::Bottom,
        }
    }
}

pub(crate) type Panels = BTreeSet<Panel>;

pub(crate) fn first_panels() -> Panels {
    Panels::from([Panel::Terminal])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    Left,
    Right,
    Bottom,
}

impl Edge {
    pub(crate) const ALL: [Self; 3] = [Self::Left, Self::Right, Self::Bottom];

    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Bottom => "bottom",
        }
    }

    pub(crate) const fn title(self) -> &'static str {
        match self {
            Self::Left => "left side bar",
            Self::Right => "right side bar",
            Self::Bottom => "bottom panel",
        }
    }

    pub(crate) const fn capital_title(self) -> &'static str {
        match self {
            Self::Left => "Left side bar",
            Self::Right => "Right side bar",
            Self::Bottom => "Bottom panel",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Area {
    pub(crate) panels: Vec<Panel>,
    pub(crate) active: Option<Panel>,
    pub(crate) is_open: bool,
    pub(crate) size: f64,
}

impl Area {
    fn of(panels: &[Panel], active: Panel, is_open: bool, size: f64) -> Self {
        Self { panels: panels.into(), active: Some(active), is_open, size }
    }

    pub(crate) fn shown(&self) -> Option<Panel> {
        self.active.filter(|_| self.is_open)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Layout([Area; 3]);

impl Layout {
    fn whole(window_width: f64) -> Self {
        use Panel::{Cases, Files, Output, Terminal};
        let cases_width = (window_width * 0.42).clamp(320.0, 720.0).round();
        Self([
            Area::of(&[Files], Files, false, 300.0),
            Area::of(&[Cases], Cases, true, cases_width),
            Area::of(&[Output, Terminal], Terminal, true, 240.0),
        ])
    }

    pub(crate) fn new(window_width: f64, panels: &Panels) -> Self {
        let mut layout = Self::whole(window_width);
        layout.keep(panels);
        layout
    }

    pub(crate) fn area(&self, edge: Edge) -> &Area {
        let Self([left, right, bottom]) = self;
        match edge {
            Edge::Left => left,
            Edge::Right => right,
            Edge::Bottom => bottom,
        }
    }

    pub(crate) fn area_mut(&mut self, edge: Edge) -> &mut Area {
        let Self([left, right, bottom]) = self;
        match edge {
            Edge::Left => left,
            Edge::Right => right,
            Edge::Bottom => bottom,
        }
    }

    fn holder(&self, panel: Panel) -> Option<Edge> {
        Edge::ALL.into_iter().find(|&edge| self.area(edge).panels.contains(&panel))
    }

    pub(crate) fn edge_of(&self, panel: Panel) -> Edge {
        self.holder(panel).unwrap_or(panel.home())
    }

    pub(crate) fn shows(&self, panel: Panel) -> bool {
        self.area(self.edge_of(panel)).shown() == Some(panel)
    }

    fn take_out(&mut self, panel: Panel) {
        let edge = self.edge_of(panel);
        let area = self.area_mut(edge);
        let Some(at) = area.panels.iter().position(|&known| known == panel) else { return };
        area.panels.remove(at);
        if area.active == Some(panel) {
            area.active = area.panels.get(at).or(area.panels.last()).copied();
        }
    }

    pub(crate) fn move_panel(&mut self, panel: Panel, to: Edge, at: Option<usize>) {
        let before = self.area(to).panels.iter().position(|&known| known == panel);
        self.take_out(panel);
        let area = self.area_mut(to);
        let at = at.map_or(usize::MAX, |at| at - usize::from(before.is_some_and(|before| before < at)));
        area.panels.insert(at.min(area.panels.len()), panel);
        area.active = Some(panel);
        area.is_open = true;
    }

    pub(crate) fn keep(&mut self, panels: &Panels) {
        for panel in Panel::ALL {
            match (panels.contains(&panel), self.holder(panel)) {
                (false, Some(_)) => self.take_out(panel),
                (true, None) => {
                    let home = self.area_mut(panel.home());
                    home.panels.push(panel);
                    home.active.get_or_insert(panel);
                }
                _ => {}
            }
        }
    }

    pub(crate) fn reveal(&mut self, panel: Panel) {
        let edge = self.edge_of(panel);
        let area = self.area_mut(edge);
        area.is_open = true;
        area.active = Some(panel);
    }

    pub(crate) fn looks_like(&self, other: &Self) -> bool {
        self.0.iter().zip(&other.0).all(|(one, other)| one == other || one.panels.is_empty() && other.panels.is_empty())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Range {
    pub(crate) size: f64,
    pub(crate) least: f64,
    pub(crate) most: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Measures {
    window: (f64, f64),
    left: f64,
    right: f64,
    bottom: f64,
}

fn gap_beside(size: f64) -> f64 {
    if size > 0.0 { GAP } else { 0.0 }
}

impl Measures {
    pub(crate) fn of(layout: &Layout, window: (f64, f64)) -> Self {
        let width = |edge| match layout.area(edge) {
            area if area.panels.is_empty() => 0.0,
            area if area.is_open => area.size,
            _ => STRIP,
        };
        let (mut left, mut right) = (width(Edge::Left), width(Edge::Right));
        let taken = left + right + gap_beside(left) + gap_beside(right) + 2.0 * OUTER;
        let mut over = taken + EDITOR_LEAST.0 - window.0;
        for (edge, size) in [(Edge::Right, &mut right), (Edge::Left, &mut left)] {
            if over > 0.0 && layout.area(edge).shown().is_some() {
                let cut = over.min(*size - SIDE_LEAST);
                *size -= cut;
                over -= cut;
            }
        }
        let bottom = match layout.area(Edge::Bottom) {
            area if area.panels.is_empty() => 0.0,
            area if area.is_open => area.size.min(Self::highest_bottom(window)).max(PANEL_LEAST),
            _ => HEAD,
        };
        Self { window, left, right, bottom }
    }

    fn highest_bottom((_, height): (f64, f64)) -> f64 {
        height - TITLE_BAR - EDITOR_TABS - OUTER - GAP - EDITOR_LEAST.1
    }

    pub(crate) fn range(&self, edge: Edge) -> Range {
        let beside = |other: f64| self.window.0 - 2.0 * OUTER - 2.0 * GAP - EDITOR_LEAST.0 - other;
        let (size, least, most) = match edge {
            Edge::Left => (self.left, SIDE_LEAST, beside(self.right)),
            Edge::Right => (self.right, SIDE_LEAST, beside(self.left)),
            Edge::Bottom => (self.bottom, PANEL_LEAST, Self::highest_bottom(self.window)),
        };
        Range { size, least, most: most.max(least) }
    }

    pub(crate) fn columns(&self) -> String {
        let Self { left, right, .. } = *self;
        let (after_left, before_right) = (gap_beside(left), gap_beside(right));
        format!("grid-template-columns: {left}px {after_left}px minmax(0, 1fr) {before_right}px {right}px")
    }

    pub(crate) fn rows(&self) -> String {
        format!("grid-template-rows: minmax(0, 1fr) {}px {}px", gap_beside(self.bottom), self.bottom)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Edge::{Bottom, Left, Right};
    use super::Panel::{Cases, Files, Output, Terminal};
    use super::*;

    const WIDTH: f64 = 1280.0;

    fn whole() -> Layout {
        Layout::new(WIDTH, &Panels::from(Panel::ALL))
    }

    #[test]
    fn test_cases_are_on_the_right_output_is_with_the_terminal_and_the_explorer_is_folded() {
        let layout = whole();
        assert_eq!(*layout.area(Left), Area::of(&[Files], Files, false, 300.0));
        assert_eq!(*layout.area(Right), Area::of(&[Cases], Cases, true, 538.0));
        assert_eq!(*layout.area(Bottom), Area::of(&[Output, Terminal], Terminal, true, 240.0));
    }

    #[test]
    fn test_cases_take_42_percent_of_the_window_between_320_and_720_pixels() {
        let widths = [600.0, 1280.0, 1500.0, 2000.0].map(|width| Layout::whole(width).area(Right).size);
        assert_eq!(widths, [320.0, 538.0, 630.0, 720.0]);
    }

    #[test]
    fn only_the_terminal_is_there_at_first() {
        let layout = Layout::new(WIDTH, &first_panels());
        assert_eq!(Edge::ALL.map(|edge| layout.area(edge).panels.clone()), [vec![], vec![], vec![Terminal]]);
        assert!(layout.shows(Terminal));
    }

    #[test]
    fn a_panel_moves_to_the_place_it_was_dropped_at() {
        for (at, expected) in [
            (Some(1), [Output, Cases, Terminal]),
            (Some(0), [Cases, Output, Terminal]),
            (None, [Output, Terminal, Cases]),
        ] {
            let mut layout = whole();
            layout.move_panel(Cases, Bottom, at);
            assert_eq!((&*layout.area(Bottom).panels, layout.area(Bottom).active), (&expected[..], Some(Cases)));
            assert_eq!((&*layout.area(Right).panels, layout.area(Right).active), (&[][..], None));
        }
    }

    #[test]
    fn the_next_tab_shows_where_a_panel_left() {
        let mut layout = whole();
        layout.reveal(Output);
        layout.move_panel(Output, Left, None);
        assert_eq!(*layout.area(Left), Area::of(&[Files, Output], Output, true, 300.0));
        assert_eq!(*layout.area(Bottom), Area::of(&[Terminal], Terminal, true, 240.0));
    }

    #[test]
    fn tabs_change_places_within_an_area() {
        let mut layout = whole();
        layout.move_panel(Cases, Bottom, None);
        for (panel, at, expected) in [
            (Output, Some(2), [Terminal, Output, Cases]),
            (Cases, Some(0), [Cases, Terminal, Output]),
            (Cases, None, [Terminal, Output, Cases]),
        ] {
            layout.move_panel(panel, Bottom, at);
            assert_eq!(layout.area(Bottom).panels, expected);
        }
    }

    #[test]
    fn a_folded_area_opens_for_a_panel_that_is_dropped_into_it_or_asked_for() {
        let mut layout = whole();
        layout.area_mut(Bottom).is_open = false;
        assert!(!layout.shows(Terminal));
        layout.move_panel(Cases, Bottom, None);
        assert!(layout.shows(Cases));
        layout.area_mut(Bottom).is_open = false;
        layout.reveal(Output);
        assert!(layout.shows(Output) && !layout.shows(Cases));
    }

    #[test]
    fn panels_that_are_off_are_left_out_and_come_back_where_they_belong() {
        let mut layout = whole();
        layout.move_panel(Terminal, Left, None);
        layout.keep(&Panels::from([Files, Output]));
        let panels = Edge::ALL.map(|edge| (layout.area(edge).panels.clone(), layout.area(edge).active));
        assert_eq!(panels, [(vec![Files], Some(Files)), (vec![], None), (vec![Output], Some(Output))]);
        layout.move_panel(Output, Right, None);
        layout.keep(&Panels::from(Panel::ALL));
        assert_eq!(layout.area(Bottom).panels, [Terminal]);
        assert_eq!(layout.area(Bottom).active, Some(Terminal));
        assert_eq!(layout.area(Right).panels, [Output, Cases]);
    }

    #[test]
    fn layouts_look_the_same_whatever_is_left_of_an_empty_area() {
        let first = Layout::new(WIDTH, &first_panels());
        for panel in [Files, Cases, Output] {
            let mut layout = first.clone();
            layout.keep(&Panels::from([panel, Terminal]));
            layout.reveal(panel);
            assert!(!layout.looks_like(&first), "{panel:?}");
            layout.keep(&first_panels());
            assert!(layout.looks_like(&first), "{panel:?}");
        }
        let changes: [fn(&mut Area); 3] =
            [|area| area.size += 1.0, |area| area.is_open = !area.is_open, |area| area.active = None];
        for change in changes {
            let mut layout = first.clone();
            change(layout.area_mut(Bottom));
            assert!(!layout.looks_like(&first));
        }
    }

    #[test]
    fn a_narrow_window_takes_from_the_right_first_and_leaves_each_side_220_pixels() {
        let mut layout = whole();
        layout.reveal(Files);
        let sizes = [2000.0, 1100.0, 860.0, 700.0].map(|width| {
            let measures = Measures::of(&layout, (width, 900.0));
            (measures.left, measures.right)
        });
        assert_eq!(sizes, [(300.0, 538.0), (300.0, 464.0), (300.0, 224.0), (220.0, 220.0)]);
        layout.area_mut(Left).is_open = false;
        assert_eq!(
            Measures::of(&layout, (700.0, 900.0)).columns(),
            "grid-template-columns: 44px 4px minmax(0, 1fr) 4px 320px"
        );
    }

    #[test]
    fn the_bottom_panel_leaves_160_pixels_to_the_editor() {
        let mut layout = Layout::new(WIDTH, &first_panels());
        let heights = [900.0, 440.0, 200.0].map(|height| Measures::of(&layout, (WIDTH, height)).bottom);
        assert_eq!(heights, [240.0, 209.0, 120.0]);
        assert_eq!(
            Measures::of(&layout, (WIDTH, 440.0)).range(Bottom),
            Range { size: 209.0, least: 120.0, most: 209.0 }
        );
        layout.area_mut(Bottom).is_open = false;
        assert_eq!(Measures::of(&layout, (WIDTH, 440.0)).rows(), "grid-template-rows: minmax(0, 1fr) 4px 34px");
        layout.keep(&Panels::new());
        assert_eq!(Measures::of(&layout, (WIDTH, 440.0)).rows(), "grid-template-rows: minmax(0, 1fr) 0px 0px");
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

        #[test]
        fn every_panel_that_is_on_is_in_one_area_and_one_of_its_tabs_shows(
            steps in prop::collection::vec((0..4_usize, 0..3_usize, 0..8_usize, 0..3_u8), 0..24),
        ) {
            let mut panels = Panels::from(Panel::ALL);
            let mut layout = Layout::new(WIDTH, &panels);
            for (panel, edge, at, action) in steps {
                let (panel, edge) = (Panel::ALL[panel], Edge::ALL[edge]);
                match action {
                    0 => {
                        if !panels.remove(&panel) {
                            panels.insert(panel);
                        }
                        layout.keep(&panels);
                    }
                    1 if panels.contains(&panel) => layout.move_panel(panel, edge, (at < 5).then_some(at)),
                    2 if panels.contains(&panel) => layout.reveal(panel),
                    _ => {}
                }
                let mut held: Vec<_> = Edge::ALL.iter().flat_map(|&edge| layout.area(edge).panels.clone()).collect();
                held.sort_unstable();
                prop_assert_eq!(held, Vec::from_iter(panels.clone()));
                for edge in Edge::ALL {
                    let Area { panels, active, .. } = layout.area(edge);
                    prop_assert!(active.map_or(panels.is_empty(), |active| panels.contains(&active)));
                }
            }
        }
    }
}
