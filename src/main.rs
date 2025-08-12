use macros::introduce;

fn main() {
    introduce!();
    introduce!("John");
    introduce!("John", 20);
    introduce!("John", 20, "book", "pen", "notebook");
}
