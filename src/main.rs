#[derive(Debug)]

struct Deck {
    cards: Vec<String>,
}

impl Deck {
    fn new() -> Self {
        let suits = vec!["Hearts", "Spades", "Diamonds"];
        let values = vec!["Ace", "Two", "Three"];

        let mut cards = Vec::new();

        for suit in &suits {
            for value in &values {
                let _card = format!("{} of {}", value, suit);

                cards.push(_card);
            }
        }

        // return Deck { cards };
        // return deck;

        //implicit return
        Deck{cards}

    }

    fn shuffle(&self){
        
        println!("there you gou ");
    }
}

fn main() {
    let deck = Deck::new();
    println!("here is your deck: {:#?}", deck);

    deck.shuffle();
}
