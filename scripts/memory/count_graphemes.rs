use std::io::Read;
use unicode_segmentation::UnicodeSegmentation;
fn main() {
    let mut source = String::new();
    std::io::stdin().read_to_string(&mut source).unwrap();
    println!("{}", source.graphemes(true).count());
}
