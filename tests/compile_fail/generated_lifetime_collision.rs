use borrowize::View;

#[derive(View)]
struct Bad<'borrowize> {
    value: &'borrowize str,
}

fn main() {}
