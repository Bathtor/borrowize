use borrowize::View;

#[derive(View)]
enum Bad {
    Value {
        #[borrowize(visibility = "pub")]
        name: String,
    },
}

fn main() {}
