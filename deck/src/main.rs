fn main() {
    println!("Hello, world!");
}


//  Part I
// use rand::{rng, seq::SliceRandom};
// 
// 
// #[derive(Debug)]
// struct Deck {
//     cards : Vec<String>
// }
// 
// impl Deck {
//     fn new() -> Self {
//         let suits = ["Heart","Dinner","Spades"];
//         let values = ["Ace", "Two", "Three"];
// 
//         let mut cards = vec![];
// 
//         for suit in &suits {
//             for value in &values {
//                 let card = format!("{value} of {suit}");
//                 cards.push(card);
//             }
// 
//         }
// 
//         Deck { cards }
//     }
// 
//     fn shuffle (&mut self){
//         let mut rng = rng();
//         self.cards.shuffle(&mut rng);
//     }
// 
//     fn deal(&mut self, num_cards: usize) -> Vec<String> {
//          self.cards.split_off(self.cards.len() - num_cards)
//     }
// }
// 
// fn main() {
//     let mut deck = Deck::new();
//     deck.shuffle();
//     let cards = deck.deal(3);
//     println!("Heres your cards{:#?}", cards);
//     println!("Heres your deck{:#?}", deck);
// }


