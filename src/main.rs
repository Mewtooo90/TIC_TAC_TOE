/*
By: <LAyne Snaith>
Date: 2026-11-11
Program Details: <Tic Tac Toe Game>
*/

mod ui;
mod utils;

use crate::ui::grid::draw_grid;
use crate::ui::image_button::ImageButton;
use crate::ui::label::Label;
use crate::ui::text_button::TextButton;
use crate::ui::text_input::TextInput;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;
use macroquad::telemetry::enable;
use macroquad::ui::widgets::Button;
use miniquad::date;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "TIC_TAC_TOE".to_string(),
        window_width: 2042,
        window_height: 1200,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let tm = TextureManager::new();

    tm.preload_with_loading_screen(&["assets/X.png", "assets/O.png", "assets/blank.png", "assets/button.png"], None, None).await;

    let mut buttons = vec![
        ImageButton::from_preload(100.0, 200.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        ImageButton::from_preload(400.0, 200.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        ImageButton::from_preload(700.0, 200.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        //row 2
        ImageButton::from_preload(100.0, 500.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        ImageButton::from_preload(400.0, 500.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        ImageButton::from_preload(700.0, 500.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        //row 3
        ImageButton::from_preload(100.0, 800.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        ImageButton::from_preload(400.0, 800.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
        ImageButton::from_preload(700.0, 800.0, 200.0, 200.0, tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/button.png").unwrap()),
    ];

    let btn_exit = TextButton::new(1900.0, 00.0, 200.0, 60.0, "X", BLUE, BLUE, 30);

    let btn_restart = TextButton::new(1500.0, 200.0, 200.0, 60.0, "Restart", BLUE, GREEN, 30);

    let mut lbl_turn = Label::new("TURN: X", 700.0, 100.0, 30);
    lbl_turn.with_colors(WHITE, Some(DARKGRAY));

    let mut lbl_winn = Label::new("winner:  ", 200.0, 100.0, 30);
    lbl_winn.with_colors(WHITE, Some(DARKGRAY));

    let mut lbl_score = Label::new("player score:", 500.0, 100.0, 30);
    lbl_turn.with_colors(WHITE, Some(DARKGRAY));

    let mut lbl_ai = Label::new("Ai score:", 850.0, 100.0, 30);
    lbl_turn.with_colors(WHITE, Some(DARKGRAY));

    let mut win = 0;

    let mut ai = false;

    let mut board = vec!["1", "2", "3", "4", "5", "6", "7", "8", "9"];

    let mut player_score = 0;

    let mut ai_score = 0;

    loop {
        clear_background(LIGHTGRAY);
        draw_grid(50.0, BLACK);


//for spots in 0..buttons.len() {
            //if buttons[spots].enabled == false {
              //  lbl_winn.set_text("TIE");
           // }
        //}






        for spot in 0..buttons.len() {
            if ai == true {
                let rand = rand::gen_range(spot, board.len());
                if rand == spot && board[spot] != "X" && board[spot] != "O" {
                    buttons[spot].set_preload(tm.get_preload("assets/O.png").unwrap(), tm.get_preload("assets/O.png").unwrap());
                    board[spot] = "O";
                    ai = false;
                    buttons[spot].enabled = false;
                    lbl_turn.set_text(" turn: X ");
                    if board[0] == ("O") && board[1] == ("O") && board[2] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[3] == ("O") && board[4] == ("O") && board[5] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[6] == ("O") && board[7] == ("O") && board[8] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[0] == ("O") && board[4] == ("O") && board[8] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[2] == ("O") && board[4] == ("O") && board[6] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[0] == ("O") && board[1] == ("O") && board[2] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[0] == ("O") && board[3] == ("O") && board[6] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[1] == ("O") && board[4] == ("O") && board[7] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if board[2] == ("O") && board[5] == ("O") && board[8] == ("O") {
                        lbl_winn.set_text("winner O");
                        for i in 0..9 {
                            buttons[i].enabled = false;
                            win = 2;
                        }
                    }
                    if win == 1 {
                        player_score += 1;
                        lbl_score.set_text(format!("player score: {}", player_score));
                        win = 0;
                    }
                    if win == 2 {
                        ai_score += 1;
                        lbl_ai.set_text(format!("Ai score: {}", ai_score));
                        win = 0;
                    }

                    break;
                }
            }

            if ai == false {
                if buttons[spot].click() {
                    buttons[spot].set_preload(tm.get_preload("assets/X.png").unwrap(), tm.get_preload("assets/X.png").unwrap());
                    board[spot] = "X";
                    ai = true;
                    buttons[spot].enabled = false;
                    lbl_turn.set_text(" turn: AI");
                    if board[0] == ("X") && board[1] == ("X") && board[2] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[3] == ("X") && board[4] == ("X") && board[5] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[6] == ("X") && board[7] == ("X") && board[8] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[0] == ("X") && board[4] == ("X") && board[8] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[2] == ("X") && board[4] == ("X") && board[6] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[0] == ("X") && board[1] == ("X") && board[2] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[0] == ("X") && board[3] == ("X") && board[6] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[1] == ("X") && board[4] == ("X") && board[7] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }
                    if board[2] == ("X") && board[5] == ("X") && board[8] == ("X") {
                        lbl_winn.set_text("winner X");
                        win = 1;
                        for i in 0..9 {
                            buttons[i].enabled = false;
                        }
                    }

                    if win == 1 {
                        player_score += 1;
                        lbl_score.set_text(format!("player score: {}", player_score));
                        win = 0;
                    }



                    break;
                }
            }
        }

        if btn_exit.click() {
            break;
        }

        if btn_restart.click() {
            board.clear();
            for spot in 0..buttons.len() {
                buttons[spot].set_preload(tm.get_preload("assets/button.png").unwrap(), tm.get_preload("assets/O.png").unwrap());
                board.push("1");
                buttons[spot].enabled = true;
            }
            lbl_winn.set_text("Winner");
        }

        lbl_turn.draw();
        lbl_winn.draw();
        lbl_score.draw();
        lbl_ai.draw();
        next_frame().await;
    }
}
//bugs=none
//fps=120
