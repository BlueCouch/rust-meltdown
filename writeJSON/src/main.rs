use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct Paragraph {
    name: String,
}

#[derive(Deserialize, Serialize)]
struct Article {
    article: String,
    author: String,
    paragraph: Vec<Paragraph>,
}

fn main() {
    let article: Article = Article {
        article: String::from("how to work with json in Crustty Crab"),
        author: String::from("Patrick Price"),
        paragraph: vec![Paragraph {
            name: String::from("pahile padhav"),
        },
        Paragraph {
            name: String::from("dusra padhav"),
        },
        Paragraph {
            name: String::from("teesra padhav"),
        }
        ],
    };


    let json = serde_json::to_string(&article).unwrap();
    println!("the json is: {}", json);
}
