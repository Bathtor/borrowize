use borrowize::View;

#[derive(View)]
#[borrowize(no_method, method_name = "as_view")]
struct Bad {
    value: String,
}

fn main() {}
