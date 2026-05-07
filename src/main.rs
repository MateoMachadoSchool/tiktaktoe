/*
By: <Mateo Machado>
Date: 2026-04-28
Program Details: <Tictaktoe vs ai>
*/

mod modules;
use crate::modules::grid::draw_grid;
use crate::modules::label::Label;
use crate::modules::text_button::TextButton;
use macroquad::prelude::*;
use miniquad::date;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "song_picker".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}


#[macroquad::main(window_conf)]
async fn main() {
    //ui set up and aswell as player turn val
    let mut btn_tl = TextButton::new(100.0, 200.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_tm = TextButton::new(150.0, 200.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_tr = TextButton::new(200.0, 200.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_ml = TextButton::new(100.0, 250.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_mm = TextButton::new(150.0, 250.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_mr = TextButton::new(200.0, 250.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_bl = TextButton::new(100.0, 300.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_bm = TextButton::new(150.0, 300.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut btn_br = TextButton::new(200.0, 300.0, 50.0, 50.0, "", BLUE, GREEN, 30);
    let mut lbl_playerturn = Label::new("Player turn 1", 50.0, 100.0, 30);
    let mut pt = 1;
 let btn_exit = TextButton::new(250.0, 50.0, 50.0, 50.0, "X", RED, PINK, 30);
 let btn_reset = TextButton::new(350.0, 50.0, 50.0, 50.0, "R", GRAY, BLUE, 30);
    
    loop {
        clear_background(WHITE);
       
       //all the ways the "x" can win by checking the text in the buttons to see if they are = to "x"
    if btn_tl.get_text() == "x" && btn_tm.get_text() == "x" && btn_tr.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_ml.get_text() == "x" && btn_mm.get_text() == "x" && btn_mr.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_bl.get_text() == "x" && btn_bm.get_text() == "x" && btn_br.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_tl.get_text() == "x" && btn_mm.get_text() == "x" && btn_br.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_tr.get_text() == "x" && btn_mm.get_text() == "x" && btn_bl.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_tl.get_text() == "x" && btn_ml.get_text() == "x" && btn_bl.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
     if btn_tm.get_text() == "x" && btn_mm.get_text() == "x" && btn_bm.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
     if btn_tr.get_text() == "x" && btn_mr.get_text() == "x" && btn_br.get_text() == "x"{
        lbl_playerturn.set_text("X wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
//all the ways the o by checking the text in the buttons to see if they are = to "O"
    if btn_tl.get_text() == "O" && btn_tm.get_text() == "O" && btn_tr.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_ml.get_text() == "O" && btn_mm.get_text() == "O" && btn_mr.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_bl.get_text() == "O" && btn_bm.get_text() == "O" && btn_br.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_tl.get_text() == "O" && btn_mm.get_text() == "O" && btn_br.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_tr.get_text() == "O" && btn_mm.get_text() == "O" && btn_bl.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
    if btn_tl.get_text() == "O" && btn_ml.get_text() == "O" && btn_bl.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
     if btn_tm.get_text() == "O" && btn_mm.get_text() == "O" && btn_bm.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
     if btn_tr.get_text() == "O" && btn_mr.get_text() == "O" && btn_br.get_text() == "O"{
        lbl_playerturn.set_text("O wins");
        btn_tl.enabled = false;
        btn_tm.enabled = false;
        btn_tr.enabled = false;
        btn_bl.enabled = false;
        btn_bm.enabled = false;
        btn_br.enabled = false;
        btn_ml.enabled = false;
        btn_mm.enabled = false;
        btn_mr.enabled = false;
    }
  
   //sets the button text to X when clicked if player turn =1 and set the button to be disabled
       if btn_tl.click() { 
        pt += 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_tl.set_text(format!("x"));
        btn_tl.enabled = false
    }
    
    if btn_tm.click() {
        pt += 1;
        btn_tm.set_text(format!("x"));
        lbl_playerturn.set_text(format!("Player turn {}", pt));
btn_tm.enabled = false
    }

if btn_tr.click() {
        pt += 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_tr.set_text(format!("x"));
        btn_tr.enabled = false
    }
    if btn_ml.click() {
        pt += 1;
        btn_ml.set_text(format!("x"));
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_ml.enabled = false
    }
    if btn_mm.click() {
        pt += 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_mm.set_text(format!("x"));
        btn_mm.enabled = false
    }
    if btn_mr.click() {
        pt += 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_mr.set_text(format!("x"));
        btn_mr.enabled = false
    }
    if btn_bl.click() {
        pt += 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_bl.set_text(format!("x"));
        btn_bl.enabled = false
    }
    if btn_bm.click() {
        pt += 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_bm.set_text(format!("x"));
        btn_bm.enabled = false
    }

    if btn_br.click() {
        pt += 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_br.set_text(format!("x"));
        btn_br.enabled = false
    }
if btn_exit.click() { // closes the program
            break;
        }

        if btn_reset.click() {//set all the buttons text to nothing and re enables them all when seting player turn back to 1
        btn_bl.set_text("");
        btn_bm.set_text("");
        btn_br.set_text("");
        btn_ml.set_text("");
        btn_mm.set_text("");
        btn_mr.set_text("");
        btn_tl.set_text("");
        btn_tm.set_text("");
        btn_tr.set_text("");
        pt = 1;
        lbl_playerturn.set_text(format!("Player turn {}", pt));
        btn_bl.enabled = true;
        btn_bm.enabled = true;
        btn_br.enabled = true;
        btn_ml.enabled = true;
        btn_mm.enabled = true;
        btn_mr.enabled = true;
        btn_tl.enabled = true;
        btn_tm.enabled = true;
        btn_tr.enabled = true;
        }
        
        
if pt ==2{ // tictaktoe ai 
rand::srand(date::now() as u64);
let rsob = rand::gen_range(1, 9);
if rsob == 1 && btn_bl.enabled == true { //if rsob = "1" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_bl.enabled = false;
btn_bl.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 2 && btn_br.enabled == true { //if rsob = "2" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_br.enabled = false;
btn_br.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 3  && btn_bm.enabled == true { //if rsob = "3" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_bm.enabled = false;
btn_bm.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 4  && btn_ml.enabled == true{//if rsob = "4" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_ml.enabled = false;
btn_ml.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 5  && btn_mm.enabled == true {//if rsob = "5" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_mm.enabled = false;
btn_mm.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 6  && btn_mr.enabled == true{//if rsob = "6" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_mr.enabled = false;
btn_mr.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 7  && btn_tl.enabled == true{//if rsob = "7" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_tl.enabled = false;
btn_tl.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 8  && btn_tm.enabled == true{//if rsob = "8" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_tm.enabled = false;
btn_tm.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
if rsob == 9  && btn_tr.enabled == true{//if rsob = "9" and that button is not disable, set the button for that to "o" and disable the button aswell seting player turn to one
btn_tr.enabled = false;
btn_tr.set_text("O");
pt = 1;
lbl_playerturn.set_text(format!("Player turn {}", pt));
}
else { // if the number is already set to disable pick new random number and not set player turn to one so it still run the code intill a tile is picked
let rsob = rand::gen_range(1, 9);
}}


        lbl_playerturn.draw();
        draw_grid(50.0, BLACK);   
        next_frame().await;
    }
}
