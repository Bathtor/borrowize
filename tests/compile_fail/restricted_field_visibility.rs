mod visibility {
    pub mod source {
        use borrowize::View;

        #[derive(View)]
        #[borrowize(view_name = "RestrictedView", view_visibility = "pub", no_method)]
        pub struct Source {
            #[borrowize(visibility = "pub(super)")]
            value: String,
        }
    }
}

fn main() {
    let view = visibility::source::RestrictedView { value: "blocked" };
    let _ = view.value;
}
