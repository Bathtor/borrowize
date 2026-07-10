use borrowize::View;

#[derive(View)]
#[borrowize(field_visibility = "pub")]
enum Bad {
    Value { name: String },
}

fn main() {}
