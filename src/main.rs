use std::io::{self, Write};
mod player;
mod table;

use player::Player;
use table::Table;

fn main() {
    let table = Table::square(3);
    let (table_canvas, mut point_vec) = table.initiate();
    println!("{}", table_canvas);
    let mut current_player = Player::Cross; // first player
    loop {
        println!(
            "{}'s turn. Enter index 1-{}",
            match current_player {
                Player::Cross => "X",
                Player::Zero => "O",
            },
            point_vec.len()
        );
        print!("> ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let index: usize = match input.trim().parse::<usize>() {
            Ok(n) => n - 1,
            Err(_) => {
                println!("Invalid Input, enter a number!");
                continue;
            }
        };
        if index >= point_vec.len() {
            eprintln!("Out of Range! Enter number from 1-{}", point_vec.len());
            continue;
        }

        if point_vec[index].is_some() {
            println!("Cell already taken!");
            continue;
        }

        point_vec[index] = Some(current_player);

        println!("{}", table.build(&point_vec));

        if let Some(winner) = table.check(&point_vec) {
            println!(
                "{} wins!",
                match winner {
                    Player::Cross => "X",
                    Player::Zero => "O",
                }
            );
            break;
        };

        // check if all cells filled
        if point_vec.iter().all(|cell| cell.is_some()) {
            println!("It's a draw!");
            break;
        };

        current_player = match current_player {
            Player::Cross => Player::Zero,
            Player::Zero => Player::Cross,
        };
    }
}
