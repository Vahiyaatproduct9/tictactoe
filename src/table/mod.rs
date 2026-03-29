use super::player::Player;
pub struct Table {
    height: u32,
    width: u32,
}
#[derive(PartialEq)]
enum Matches {
    Player(Player),
    None,
    NoMatch,
}
impl Table {
    pub fn initiate(&self) -> (String, Vec<Option<Player>>) {
        let vec_length = (self.height * self.width) as usize;
        let mut point_vector: Vec<Option<Player>> = Vec::new();
        point_vector.resize_with(vec_length, || None);
        let table_build = self.build(&point_vector);
        (table_build, point_vector)
    }

    pub fn build(&self, point_vec: &[Option<Player>]) -> String {
        let mut base_column_vec = Vec::<String>::new();
        for _ in 0..self.width {
            base_column_vec.push("-".to_string());
        }
        let base_column = format!("+{}+", base_column_vec.join("+"));
        let mut rows = Vec::<String>::new();
        for i in 0..self.height {
            let mut temp_row = Vec::<String>::new();
            for j in 0..self.width {
                let index = ((i * self.width) + j) as usize;
                if let Some(Some(p)) = point_vec.get(index) {
                    if let Player::Cross = p {
                        temp_row.push("X".to_string());
                    } else {
                        temp_row.push("O".to_string());
                    }
                } else {
                    temp_row.push(" ".to_string())
                };
            }
            rows.push(format!("|{}|", temp_row.join("|")));
        }
        let mut res_vec = Vec::<String>::new();
        let base_column_next_line = base_column;
        res_vec.push(base_column_next_line.clone());
        for element in rows {
            res_vec.push(element);
            res_vec.push(base_column_next_line.clone());
        }
        res_vec.join("\n")
    }

    pub fn square(length: u32) -> Table {
        Table {
            height: length,
            width: length,
        }
    }
    pub fn find_table_index(&self, x: u32, y: u32) -> usize {
        let length = self.height;
        (((x - 1) * length) + (y - 1)) as usize
    }

    pub fn find_vector_index(&self, idx: usize) -> (u32, u32) {
        let length = self.height;
        let mut x: u32 = idx as u32 % length;
        let y: u32 = idx as u32 / length;
        if x == 0 {
            x = length
        };
        (x, y)
    }
    pub fn check(&self, point_vec: &[Option<Player>]) -> Option<Player> {
        // assuming table is a square
        let winner = self.check_linear(point_vec);
        println!("linear check: {:?}", winner);
        if winner.is_some() {
            return winner;
        }
        self.check_diagonal(point_vec)
    }

    fn check_linear(&self, point_vec: &[Option<Player>]) -> Option<Player> {
        let length = point_vec.len().isqrt();

        // check LTR
        for i in 0..length {
            let start = i * length;
            let mut matches: Matches = Matches::NoMatch;
            for j in start..start + length {
                if let Some(Some(point)) = point_vec.get(j) {
                    match matches {
                        Matches::Player(p) => {
                            if p != *point {
                                break;
                            } else if j == start + length - 1 {
                                return Some(p);
                            }
                        }
                        Matches::NoMatch => {
                            matches = Matches::Player(*point);
                        }
                        Matches::None => {}
                    }
                }
            }
        }

        // check Top to Bottom
        for i in 0..length {
            let mut matches: Matches = Matches::NoMatch;
            for j in 0..length {
                let index = i + (j * length);
                if let Some(Some(point)) = point_vec.get(index) {
                    match matches {
                        Matches::Player(p) => {
                            if p != *point {
                                break;
                            } else if j == length - 1 {
                                return Some(p);
                            }
                        }
                        Matches::NoMatch => {
                            matches = Matches::Player(*point);
                        }
                        _ => {}
                    }
                } else {
                    break;
                }
            }
        }
        None
    }

    fn check_diagonal(&self, point_vec: &[Option<Player>]) -> Option<Player> {
        // check TL to BR
        let length = point_vec.len().isqrt();
        let mut matches = Matches::NoMatch;
        for i in 0..length {
            let index = i * (length + 1);
            if let Some(Some(point)) = point_vec.get(index) {
                match matches {
                    Matches::NoMatch => {
                        matches = Matches::Player(*point);
                    }
                    Matches::Player(p) => {
                        if p == *point && i == length - 1 {
                            return Some(p);
                        }
                    }
                    Matches::None => {
                        break;
                    }
                }
            }
        }

        // check TR to BL
        let mut matches = Matches::NoMatch;
        for i in 0..length {
            let index = length + (i * (length - 1));
            if let Some(Some(point)) = point_vec.get(index) {
                match matches {
                    Matches::NoMatch => {
                        matches = Matches::Player(*point);
                    }
                    Matches::Player(p) => {
                        if p == *point && i == length - 1 {
                            return Some(p);
                        }
                    }
                    Matches::None => {
                        break;
                    }
                }
            }
        }
        None
    }
}
fn get_check_positions(x: u32, y: u32) -> Vec<(u32, u32)> {
    let mut res = Vec::<(u32, u32)>::new();
    for i in -1..=1 {
        for j in -1..=1 {
            if i == 0 && j == 0 {
                continue;
            }
            res.push((x + i as u32, y + j as u32));
        }
    }
    res
}
