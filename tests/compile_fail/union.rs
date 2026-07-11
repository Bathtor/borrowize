use borrowize::View;

#[derive(View)]
union Bad {
    value: u64,
}

fn main() {}
