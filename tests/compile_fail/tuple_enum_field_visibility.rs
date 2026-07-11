use borrowize::View;

#[derive(View)]
enum Bad {
    Tuple(#[borrowize(visibility = "pub")] String),
}

fn main() {}
