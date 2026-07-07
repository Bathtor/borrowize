use borrowize::View;

#[derive(View)]
struct Bad {
    #[borrowize(visibility = "private")]
    value: String,
}

fn main() {}
