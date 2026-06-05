/*
By: <Abdul baig>
Date: 2026-03-10
Program Details: <bobs store gui for his employees>
*/

mod modules;
use crate::modules::grid::draw_grid;
use crate::modules::label::Label;
use crate::modules::text_button::TextButton;
use crate::modules::text_input::TextInput;
use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "bobstore".to_string(),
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
    let btn_exit = TextButton::new(950.0, 0.0, 50.0, 50.0, "X", RED, BLACK, 50);

    let btn_total = TextButton::new(550.0, 600.0, 200.0, 50.0, "Calculate Total", GREEN, DARKGREEN, 30);

    let mut lbl_total = Label::new("Owed:", 50.0, 80.0, 30);
    lbl_total.with_fixed_size(400.0, 200.0);

    let mut answer: f32 = 0.0;
    let mut txt_apple = TextInput::new(550.0, 100.0, 50.0, 50.0, 25.0);

    let lbl_apple = Label::new("Apple: $2.50", 550.0, 80.0, 30);

    let mut txt_banana = TextInput::new(550.0, 200.0, 50.0, 50.0, 25.0);

    let lbl_banana = Label::new("Banana: $2.75", 550.0, 180.0, 30);

    let mut txt_lawn_mower = TextInput::new(550.0, 300.0, 50.0, 50.0, 25.0);

    let lbl_lawn_mower = Label::new("Lawn mower: $325.99", 550.0, 280.0, 30);

    let mut txt_headphones = TextInput::new(550.0, 400.0, 50.0, 50.0, 25.0);

    let lbl_headphones = Label::new("Headphones: $70.99", 550.0, 380.0, 30);

    let mut txt_fridge = TextInput::new(550.0, 500.0, 50.0, 50.0, 25.0);

    let lbl_fridge = Label::new("Fridge: $524.99", 550.0, 480.0, 30);

    let mut lbl_usercash = Label::new("Cash: ", 50.0, 300.0, 30);
    lbl_usercash.with_fixed_size(400.0, 200.0);
    let mut txt_cash = TextInput::new(50.0, 200.0, 200.0, 50.0, 25.0);

    let btn_change = TextButton::new(50.0, 600.0, 200.0, 50.0, "Calculate Change", GREEN, DARKGREEN, 30);

    let apples: f32 = 2.50;
    let bananas: f32 = 2.75;
    let lawn_mowers: f32 = 325.99;
    let headphones: f32 = 70.99;
    let fridges: f32 = 524.99;

    loop {
        clear_background(WHITE);


        if btn_exit.click() {
            break;
        }

        if btn_total.click() {
            if txt_apple.get_text().is_empty() {
                txt_apple.set_text("0");
            }

            if txt_banana.get_text().is_empty() {
                txt_banana.set_text("0");
            }

            if txt_lawn_mower.get_text().is_empty() {
                txt_lawn_mower.set_text("0");
            }

            if txt_headphones.get_text().is_empty() {
                txt_headphones.set_text("0");
            }

            if txt_fridge.get_text().is_empty() {
                txt_fridge.set_text("0");
            }
            let input1 = txt_apple.get_text().parse::<f32>();
            let input2 = txt_banana.get_text().parse::<f32>();
            let input3 = txt_lawn_mower.get_text().parse::<f32>();
            let input4 = txt_headphones.get_text().parse::<f32>();
            let input5 = txt_fridge.get_text().parse::<f32>();
            if let (Ok(input1), Ok(input2), Ok(input3), Ok(input4), Ok(input5)) = (input1, input2, input3, input4, input5) {
                answer = ((apples * input1) + (bananas * input2) + (lawn_mowers * input3) + (headphones * input4) + (fridges * input5)) * 1.13;

                lbl_total.set_text(format!("Customer Owes (With Tax): ${:.2}", answer));
            } else {
                lbl_total.set_text("Invalid Input");
            }
        }

        if btn_change.click() {
            if txt_cash.get_text().is_empty() {
                txt_cash.set_text("0");
            }

            let cash: f32 = txt_cash.get_text().trim().parse().unwrap_or(0.0);
            if cash >= answer as f32 {
                lbl_usercash.set_text(&format!("You can afford this! Your cash back is : ${:.2}", cash - answer as f32));
            } else {
                lbl_usercash.set_text(&format!(
                    "You cannot afford this! \n All the items Total to:${:.2} you have : ${:.2}",
                    answer, cash
                ));
            }
        }

        lbl_usercash.draw();

        lbl_total.draw();

        lbl_apple.draw();

        lbl_banana.draw();

        lbl_fridge.draw();

        lbl_headphones.draw();

        lbl_lawn_mower.draw();

        txt_apple.draw();

        txt_banana.draw();

        txt_lawn_mower.draw();

        txt_headphones.draw();

        txt_fridge.draw();

        txt_cash.draw();

        next_frame().await;
    }
}
