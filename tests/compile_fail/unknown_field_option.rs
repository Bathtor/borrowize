use borrowize::View;

#[derive(View)]
struct Bad {
    #[borrowize(short = "pub")]
    value: String,
}

fn main() {}
