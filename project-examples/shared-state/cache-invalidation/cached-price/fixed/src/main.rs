mod price;
use price::Price;

fn main() {
    let mut price = Price::default();
    price.total();
    price.set(5);
    println!("{}", price.total());
}
