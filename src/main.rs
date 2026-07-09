trait Borrowable {
    fn borrow(&self);
    fn return_book(&self) {
        println!("Book returned!");
    }
}
struct Book {
    title: String,
    author: String,
    pages: u32,
}
impl Book {
    fn new(title: String, author: String, pages: u32) -> Self {
        Self {
            title,
            author,
            pages,
        }
    }
    fn is_big(&self) -> bool {
        self.pages > 300
    }
}
impl Borrowable for Book {
    fn borrow(&self) {
        println!("Borrowing book: {}", self.title);
    }
}
fn main() {
    let book1 = Book::new("Rust".to_string(), "Sam".to_string(), 350);
    let book2 = Book::new("Light nights".to_string(), "Dastayofski".to_string(), 189);
    book1.borrow();
    book2.borrow();
    book1.return_book();
    book2.return_book();
    println!("{}", book1.is_big());
    println!("{}", book2.is_big());
}
