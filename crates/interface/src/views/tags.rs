use super::parts::View;

macro_rules! tags {
    ($($tag:ident)*) => {
        $(pub(super) fn $tag() -> View {
            View::new(stringify!($tag))
        })*
    };
}

tags! {
    a b button code details dialog div em footer h1 h2 h3 header input label li main nav option p path pre section select span summary svg table tbody td textarea th thead tr ul
}
