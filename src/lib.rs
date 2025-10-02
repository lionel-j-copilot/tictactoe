use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, MouseEvent, Window};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Player {
    X,
    O,
}

impl Player {
    fn symbol(&self) -> &str {
        match self {
            Player::X => "X",
            Player::O => "O",
        }
    }

    fn other(&self) -> Player {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Occupied(Player),
}

struct Game {
    board: [Cell; 9],
    current_player: Player,
    game_over: bool,
    winner: Option<Player>,
}

impl Game {
    fn new() -> Self {
        Game {
            board: [Cell::Empty; 9],
            current_player: Player::X,
            game_over: false,
            winner: None,
        }
    }

    fn make_move(&mut self, index: usize) -> bool {
        if self.game_over || index >= 9 || self.board[index] != Cell::Empty {
            return false;
        }

        self.board[index] = Cell::Occupied(self.current_player);

        if let Some(winner) = self.check_winner() {
            self.game_over = true;
            self.winner = Some(winner);
        } else if self.is_board_full() {
            self.game_over = true;
        } else {
            self.current_player = self.current_player.other();
        }

        true
    }

    fn check_winner(&self) -> Option<Player> {
        let winning_combinations = [
            [0, 1, 2], [3, 4, 5], [6, 7, 8], // rows
            [0, 3, 6], [1, 4, 7], [2, 5, 8], // columns
            [0, 4, 8], [2, 4, 6],             // diagonals
        ];

        for combo in &winning_combinations {
            if let Cell::Occupied(player) = self.board[combo[0]] {
                if self.board[combo[1]] == Cell::Occupied(player)
                    && self.board[combo[2]] == Cell::Occupied(player)
                {
                    return Some(player);
                }
            }
        }

        None
    }

    fn is_board_full(&self) -> bool {
        self.board.iter().all(|&cell| cell != Cell::Empty)
    }

    fn reset(&mut self) {
        self.board = [Cell::Empty; 9];
        self.current_player = Player::X;
        self.game_over = false;
        self.winner = None;
    }
}

static mut GAME: Option<Game> = None;

fn window() -> Window {
    web_sys::window().expect("no global `window` exists")
}

fn document() -> Document {
    window().document().expect("should have a document on window")
}

fn get_element_by_id(id: &str) -> Element {
    document()
        .get_element_by_id(id)
        .expect(&format!("should have element with id '{}'", id))
}

fn render_board() {
    let game = unsafe { GAME.as_ref().unwrap() };
    
    for (i, cell) in game.board.iter().enumerate() {
        let cell_element = get_element_by_id(&format!("cell-{}", i));
        
        match cell {
            Cell::Empty => {
                cell_element.set_inner_html("");
                cell_element.class_list().remove_1("x").ok();
                cell_element.class_list().remove_1("o").ok();
            }
            Cell::Occupied(Player::X) => {
                cell_element.set_inner_html("X");
                cell_element.class_list().add_1("x").ok();
                cell_element.class_list().remove_1("o").ok();
            }
            Cell::Occupied(Player::O) => {
                cell_element.set_inner_html("O");
                cell_element.class_list().add_1("o").ok();
                cell_element.class_list().remove_1("x").ok();
            }
        }
    }

    let status = get_element_by_id("status");
    if game.game_over {
        if let Some(winner) = game.winner {
            status.set_inner_html(&format!(
                "🎉 <span class='winner'>플레이어 {} 승리!</span>",
                winner.symbol()
            ));
        } else {
            status.set_inner_html("🤝 무승부!");
        }
    } else {
        status.set_inner_html(&format!(
            "현재 차례: <span class='current-player'>플레이어 {}</span>",
            game.current_player.symbol()
        ));
    }
}

#[wasm_bindgen]
pub fn init() {
    unsafe {
        GAME = Some(Game::new());
    }

    // Set up cell click handlers
    for i in 0..9 {
        let cell = get_element_by_id(&format!("cell-{}", i));
        let closure = Closure::wrap(Box::new(move |_event: MouseEvent| {
            cell_clicked(i);
        }) as Box<dyn FnMut(_)>);

        cell.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())
            .unwrap();
        closure.forget();
    }

    // Set up reset button
    let reset_button = get_element_by_id("reset-btn");
    let reset_closure = Closure::wrap(Box::new(move |_event: MouseEvent| {
        reset_game();
    }) as Box<dyn FnMut(_)>);

    reset_button
        .add_event_listener_with_callback("click", reset_closure.as_ref().unchecked_ref())
        .unwrap();
    reset_closure.forget();

    render_board();
}

fn cell_clicked(index: usize) {
    let game = unsafe { GAME.as_mut().unwrap() };
    
    if game.make_move(index) {
        render_board();
    }
}

fn reset_game() {
    let game = unsafe { GAME.as_mut().unwrap() };
    game.reset();
    render_board();
}
