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
    let btn_total = TextButton::new(550.0, 600.0, 200.0, 60.0, "Calculate Total", GREEN, DARKGREEN, 30);

    let mut lbl_total = Label::new("Total:", 50.0, 80.0, 30);
    lbl_total.with_fixed_size(100.0, 50.0);

    let mut txt_item1 = TextInput::new(550.0, 100.0, 50.0, 50.0, 25.0);

    let lbl_apple = Label::new("Apple: $2.50", 550.0, 80.0, 30);

    let mut txt_item2 = TextInput::new(550.0, 200.0, 50.0, 50.0, 25.0);

    let lbl_banana = Label::new("Banana: $2.75", 550.0, 180.0, 30);

    let mut txt_item3 = TextInput::new(550.0, 300.0, 50.0, 50.0, 25.0);

    let lbl_lawn_mower = Label::new("Lawn mower: $325.99", 550.0, 280.0, 30);

    let mut txt_item4 = TextInput::new(550.0, 400.0, 50.0, 50.0, 25.0);

    let lbl_headphones = Label::new("Headphones: $70.99", 550.0, 380.0, 30);

    let mut txt_item5 = TextInput::new(550.0, 500.0, 50.0, 50.0, 25.0);

    let lbl_fridge = Label::new("Fridge: $524.99", 550.0, 480.0, 30);
   
    fn calculate_total(apples: f32, bananas: f32, mowers: f32, headphones: f32, fridges: f32) -> f32 {
        
    // 1. Multiply each item quantity by its price
    // 2. Sum those results together
    
    0.0 // Placeholder return so the code compiles while you work
}


    loop {
        clear_background(WHITE);

        draw_grid(50.0, BLACK);

        if btn_total.click() {}

        lbl_total.draw();

        lbl_apple.draw();

        lbl_banana.draw();

        lbl_fridge.draw();

        lbl_headphones.draw();

        lbl_lawn_mower.draw();

        txt_item1.draw();

        txt_item2.draw();

        txt_item3.draw();

        txt_item4.draw();

        txt_item5.draw();

        next_frame().await;
        calculate_total(2.50, 2.75, 325.99, 70.99, 524.99);
    }
}
