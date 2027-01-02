use browser::{Node, Task};

use crate::layout::{Edge, Layout, Measures, Panel, Panels, Range, first_panels};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Drop {
    Tab { edge: Edge, at: usize },
    Body { edge: Edge, at: usize },
    BesideEditor(Edge),
}

impl Drop {
    pub(crate) fn area(self) -> Option<Edge> {
        match self {
            Self::Tab { edge, .. } | Self::Body { edge, .. } => Some(edge),
            Self::BesideEditor(_) => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Menu {
    pub(crate) panel: Panel,
    pub(crate) position: (f64, f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Resizing {
    pub(crate) edge: Edge,
    origin: f64,
    size: f64,
    least: f64,
    most: f64,
}

#[derive(Debug)]
pub(crate) struct Dock {
    pub(crate) window: (f64, f64),
    pub(crate) panels: Panels,
    pub(crate) layout: Layout,
    pub(crate) dragged: Option<Panel>,
    pub(crate) shows_drag: bool,
    pub(crate) drop: Option<Drop>,
    pub(crate) menu: Option<Menu>,
    pub(crate) resizing: Option<Resizing>,
    pub(crate) starts_drag: Option<Task>,
}

fn along(edge: Edge, (left, top): (f64, f64)) -> f64 {
    if edge == Edge::Bottom { top } else { left }
}

const EDGE_SHARE: f64 = 0.34;
const KEY_STEP: f64 = 20.0;

pub(crate) fn edge_near(node: &Node, (left, top): (f64, f64)) -> Option<Edge> {
    let place = node.rectangle();
    let across = (left - place.left) / place.width;
    let down = (top - place.top) / place.height;
    let distances = [(Edge::Left, across), (Edge::Right, 1.0 - across), (Edge::Bottom, 1.0 - down)];
    let (edge, distance) = distances.into_iter().min_by(|(_, one), (_, other)| one.total_cmp(other))?;
    (distance < EDGE_SHARE).then_some(edge)
}

impl Dock {
    pub(crate) fn new(window: (f64, f64), panels: Panels) -> Self {
        Self {
            window,
            layout: Layout::new(window.0, &panels),
            panels,
            dragged: None,
            shows_drag: false,
            drop: None,
            menu: None,
            resizing: None,
            starts_drag: None,
        }
    }

    pub(crate) fn measures(&self) -> Measures {
        Measures::of(&self.layout, self.window)
    }

    pub(crate) fn has(&self, panel: Panel) -> bool {
        self.panels.contains(&panel)
    }

    pub(crate) fn show(&mut self, panel: Panel) -> bool {
        let is_there = self.has(panel);
        if is_there {
            self.layout.reveal(panel);
        }
        is_there
    }

    pub(crate) fn turn(&mut self, panel: Panel, is_on: bool) {
        if is_on {
            self.panels.insert(panel);
        } else {
            self.panels.remove(&panel);
        }
        self.layout.keep(&self.panels);
        self.show(panel);
    }

    pub(crate) fn reset_layout(&mut self) {
        self.menu = None;
        self.layout = Layout::new(self.window.0, &self.panels);
    }

    pub(crate) fn reset(&mut self) {
        self.panels = first_panels();
        self.reset_layout();
    }

    pub(crate) fn is_untouched(&self) -> bool {
        self.panels == first_panels() && self.layout.looks_like(&Layout::new(self.window.0, &self.panels))
    }

    pub(crate) fn move_panel(&mut self, panel: Panel, to: Edge) {
        self.menu = None;
        self.layout.move_panel(panel, to, None);
    }

    pub(crate) fn toggle(&mut self, edge: Edge) {
        let area = self.layout.area_mut(edge);
        area.is_open = !area.is_open;
    }

    pub(crate) fn let_go(&mut self) {
        self.dragged = None;
        self.shows_drag = false;
        self.drop = None;
        self.starts_drag = None;
    }

    pub(crate) fn drop_here(&mut self) {
        if let Some((panel, drop)) = self.dragged.zip(self.drop) {
            match drop {
                Drop::Tab { edge, at } | Drop::Body { edge, at } => self.layout.move_panel(panel, edge, Some(at)),
                Drop::BesideEditor(edge) => self.layout.move_panel(panel, edge, None),
            }
        }
        self.let_go();
    }

    pub(crate) fn start_resizing(&mut self, edge: Edge, position: (f64, f64)) {
        let range = self.measures().range(edge);
        let origin = along(edge, position);
        self.resizing = Some(Resizing { edge, origin, size: range.size, least: range.least, most: range.most });
    }

    pub(crate) fn resize_with_key(&mut self, edge: Edge, key: &str) -> bool {
        let Range { size, least, most } = self.measures().range(edge);
        let (grow, shrink) = match edge {
            Edge::Left => ("ArrowRight", "ArrowLeft"),
            Edge::Right => ("ArrowLeft", "ArrowRight"),
            Edge::Bottom => ("ArrowUp", "ArrowDown"),
        };
        let wanted = match key {
            _ if key == grow => size + KEY_STEP,
            _ if key == shrink => size - KEY_STEP,
            "Home" => least,
            "End" => most,
            _ => return false,
        };
        self.layout.area_mut(edge).size = wanted.clamp(least, most);
        true
    }

    pub(crate) fn resize(&mut self, position: (f64, f64)) {
        let Some(Resizing { edge, origin, size, least, most }) = self.resizing else { return };
        let moved = along(edge, position) - origin;
        let wanted = if edge == Edge::Left { size + moved } else { size - moved };
        let area = self.layout.area_mut(edge);
        area.is_open = wanted >= least / 2.0;
        if area.is_open {
            area.size = wanted.clamp(least, most).round();
        }
    }
}

#[cfg(test)]
mod tests {
    use browser::Rectangle;

    use super::Edge::{Bottom, Left, Right};
    use super::Panel::{Cases, Files, Output, Terminal};
    use super::*;

    fn whole() -> Dock {
        Dock::new((1280.0, 900.0), Panels::from(Panel::ALL))
    }

    #[test]
    fn a_panel_that_is_off_can_not_show_and_one_that_is_turned_on_does() {
        let mut dock = Dock::new((1280.0, 900.0), first_panels());
        assert!(!dock.show(Cases) && dock.is_untouched());
        for panel in [Files, Cases, Output] {
            dock.turn(panel, true);
            assert!(dock.layout.shows(panel));
        }
        assert_eq!(dock.layout.area(Bottom).panels, [Terminal, Output]);
        dock.reset_layout();
        assert_eq!(dock.layout, whole().layout);
        dock.reset();
        assert!(dock.is_untouched());
    }

    #[test]
    fn a_dragged_edge_resizes_its_area_within_its_limits_and_folds_it_when_it_is_nearly_gone() {
        let mut dock = whole();
        for (edge, from, to, expected) in [
            (Right, (742.0, 0.0), (700.2, 9.0), (true, 580.0)),
            (Right, (700.0, 0.0), (1100.0, 0.0), (true, 220.0)),
            (Right, (1060.0, 0.0), (1175.0, 0.0), (false, 220.0)),
            (Bottom, (0.0, 660.0), (9.0, 0.0), (true, 669.0)),
            (Bottom, (0.0, 231.0), (9.0, 750.0), (true, 150.0)),
        ] {
            dock.start_resizing(edge, from);
            dock.resize(to);
            let area = dock.layout.area(edge);
            assert_eq!((area.is_open, area.size), expected, "{edge:?} from {from:?} to {to:?}");
        }
        dock.resize((0.0, 749.0));
        assert_eq!(dock.layout.area(Bottom).size, 151.0, "the size counts from where the drag began");
        dock.resizing = None;
        dock.resize((0.0, 0.0));
        assert_eq!(dock.layout.area(Bottom).size, 151.0);
    }

    #[test]
    fn keys_resize_an_area_by_20_pixels_or_to_its_limits() {
        let mut dock = whole();
        dock.layout.reveal(Files);
        for (edge, key, expected) in [
            (Left, "ArrowRight", 320.0),
            (Left, "ArrowLeft", 300.0),
            (Left, "Home", 220.0),
            (Left, "ArrowLeft", 220.0),
            (Right, "ArrowLeft", 558.0),
            (Right, "End", 724.0),
            (Bottom, "ArrowUp", 260.0),
            (Bottom, "ArrowDown", 240.0),
            (Bottom, "End", 669.0),
        ] {
            assert!(dock.resize_with_key(edge, key));
            assert_eq!(dock.layout.area(edge).size, expected, "{edge:?} {key}");
        }
        assert!(!dock.resize_with_key(Left, "ArrowUp") && !dock.resize_with_key(Bottom, "Enter"));
    }

    #[test]
    fn a_folded_area_opens_again_when_its_edge_is_dragged_back() {
        let mut dock = whole();
        dock.layout.reveal(Files);
        dock.start_resizing(Left, (300.0, 0.0));
        let states = [100.0, 250.0].map(|left| {
            dock.resize((left, 0.0));
            (dock.layout.area(Left).is_open, dock.layout.area(Left).size)
        });
        assert_eq!(states, [(false, 300.0), (true, 250.0)]);
    }

    #[test]
    fn a_panel_dropped_near_an_edge_of_the_editor_goes_to_that_side() {
        let editor = Node::element("div");
        editor.place(Rectangle { left: 100.0, top: 100.0, width: 1000.0, height: 500.0 });
        let near = |left, top| edge_near(&editor, (left, top));
        assert_eq!(
            [near(120.0, 300.0), near(1000.0, 300.0), near(600.0, 590.0)],
            [Some(Left), Some(Right), Some(Bottom)]
        );
        assert_eq!([near(600.0, 350.0), near(600.0, 110.0)], [None, None]);
    }

    #[test]
    fn a_drop_moves_what_is_dragged_and_nothing_else() {
        let mut dock = whole();
        dock.drop = Some(Drop::BesideEditor(Left));
        dock.drop_here();
        assert_eq!(dock.layout, whole().layout);
        dock.dragged = Some(Cases);
        dock.drop = Some(Drop::Tab { edge: Bottom, at: 1 });
        dock.drop_here();
        assert_eq!(dock.layout.area(Bottom).panels, [Output, Cases, Terminal]);
        assert_eq!((dock.dragged, dock.drop), (None, None));
    }
}
