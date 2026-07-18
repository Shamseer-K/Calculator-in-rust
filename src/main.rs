use gtk4::Button;   
use gtk4::prelude::*;
use gtk4::Application;
use gtk4::ApplicationWindow;
use std::rc::Rc;
use std::cell::Cell;



fn evaluate(expr: &str) -> Option<f64> {

    let mut numbers: Vec<f64> = Vec::new();
    let mut operators: Vec<char> = Vec::new();


    let mut i = 0;
    let bytes = expr.as_bytes();
    let len = expr.len();

    while i < len {
        if bytes[i] == b' ' {
            i += 1;
            continue;
        }

        if bytes[i] == b'.' || (bytes[i] >= b'0' && bytes[i] <= b'9') {
            let start = i;
            while i < len && (bytes[i] == b'.' || bytes[i] >= b'0' && bytes[i] <= b'9') {
                i += 1;
            }
            let number: f64 = expr[start..i].parse().ok()?;
            numbers.push(number);
        }else if bytes[i] == b'+' || bytes[i] == b'-' || bytes[i] == b'*' || bytes[i] == b'/' {
            operators.push(bytes[i] as char);
            i += 1;
            
        }else {
            return None;
        }
    } 
    let mut j = 0;
    while j < operators.len() {
        if operators[j] == '*' || operators[j] == '/' {
            let result = if operators[j] == '*' {
                numbers[j] * numbers[j+1]
            }else {
                numbers[j] / numbers[j+1]
            };
            numbers[j] = result;
            numbers.remove(j+1);
            operators.remove(j);

        }else {
            j += 1;
        }
    }

    let mut  result = numbers[0];
    for j in 0..operators.len() {
        match operators[j] {
            '+' => result += numbers[j+1],
            '-' => result -= numbers[j+1],
            _ => return None,
        };
    }

    println!("{}",result);
    return Some(result);
}

#[cfg(test)]
mod tests {
    use super::evaluate;

    #[test]
    fn evaluates_basic_expression() {
        assert_eq!(evaluate("78+2"), Some(80.0));
        assert_eq!(evaluate("4 + 5 * 2"), Some(14.0));
    }
}


 


fn on_activate(app: &gtk4::Application) {

    let window = ApplicationWindow::new(app);
    window.set_title(Some("Calculator"));
    window.set_default_size(550, 700);

    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);

    let text_field = gtk4::Entry::builder()
        .placeholder_text("Enter")
        .margin_top(20)
        .margin_start(20)
        .margin_end(20)
        .height_request(70)
        .vexpand(true)
        .build();


    let grid = gtk4::Grid::builder()
        .margin_start(20)
        .margin_end(20)
        .margin_top(15)
        .margin_bottom(15)
        .build();
    
    grid.set_row_homogeneous(true);
    grid.set_column_homogeneous(true);
    grid.set_row_spacing(15);
    grid.set_column_spacing(15);


    let button7 = Button::with_label("7");
    button7.set_hexpand(true);
    button7.set_vexpand(true);
    button7.set_focus_on_click(false);

    let button8 = Button::with_label("8");
    button8.set_hexpand(true);
    button8.set_vexpand(true);
    button8.set_focus_on_click(false);

    let button9 = Button::with_label("9");
    button9.set_hexpand(true);
    button9.set_vexpand(true);
    button9.set_focus_on_click(false);

    let button4 = Button::with_label("4");
    button4.set_hexpand(true);
    button4.set_vexpand(true);
    button4.set_focus_on_click(false);

    let button5 = Button::with_label("5");
    button5.set_hexpand(true);
    button5.set_vexpand(true);
    button5.set_focus_on_click(false);

    let button6 = Button::with_label("6");
    button6.set_hexpand(true);
    button6.set_vexpand(true);
    button6.set_focus_on_click(false);

    let button1 = Button::with_label("1");
    button1.set_hexpand(true);
    button1.set_vexpand(true);
    button1.set_focus_on_click(false);

    let button2 = Button::with_label("2");
    button2.set_hexpand(true);
    button2.set_vexpand(true);
    button2.set_focus_on_click(false);

    let button3 = Button::with_label("3");
    button3.set_hexpand(true);
    button3.set_vexpand(true);
    button3.set_focus_on_click(false);

    let button0 = Button::with_label("0");
    button0.set_hexpand(true);
    button0.set_vexpand(true);
    button0.set_focus_on_click(false);

    let button_plus = Button::with_label("+") ;
    button_plus.set_hexpand(true);
    button_plus.set_vexpand(true);
    button_plus.set_focus_on_click(false);

    let button_minus = Button::with_label("-") ;
    button_minus.set_hexpand(true);
    button_minus.set_vexpand(true);
    button_minus.set_focus_on_click(false);

    let button_mul = Button::with_label("x") ;
    button_mul.set_hexpand(true);
    button_mul.set_vexpand(true);
    button_mul.set_focus_on_click(false);

    let button_equal = Button::with_label("=") ;
    button_equal.set_hexpand(true);
    button_equal.set_vexpand(true);
    button_equal.set_focus_on_click(false);
    
    let button_dot = Button::with_label(".");
    button_dot.set_hexpand(true);
    button_dot.set_vexpand(true);
    button_dot.set_focus_on_click(false);

    let button_clr = Button::with_label("C");
    button_clr.set_hexpand(true);
    button_clr.set_vexpand(true);
    button_clr.set_focus_on_click(false);

    let button_div = Button::with_label("/");
    button_div.set_hexpand(true);
    button_div.set_vexpand(true);
    button_div.set_focus_on_click(false);


    grid.attach(&button7, 0, 0, 1, 1);
    grid.attach(&button8, 1, 0, 1, 1);
    grid.attach(&button9, 2, 0, 1, 1);

    grid.attach(&button4, 0, 1, 1, 1);
    grid.attach(&button5, 1, 1, 1, 1);
    grid.attach(&button6, 2, 1, 1, 1);

    grid.attach(&button1, 0, 2, 1, 1);
    grid.attach(&button2, 1, 2, 1, 1);
    grid.attach(&button3, 2, 2, 1, 1);
    grid.attach(&button0, 1,3,1,1);


    grid.attach(&button_plus, 3,0,1,1);
    grid.attach(&button_minus, 3,1,1,1);
    grid.attach(&button_mul, 3,2,1,1);
    grid.attach(&button_div,3,3,1,1);
    grid.attach(&button_equal, 1,4,3,1);
    grid.attach(&button_dot,2,3, 1,1);
    grid.attach(&button_clr,0,3,1,2);

    main_box.append(&text_field);
    main_box.append(&grid);

    window.set_child(Some(&main_box));

    let calculated = Rc::new(Cell::new(false));


    let key_controller = gtk4::EventControllerKey::new();

    let just_calculated_key = calculated.clone();
    let entry_key = text_field.clone();

    key_controller.connect_key_pressed(move |_, _, _, _| {
        if just_calculated_key.get() {
        entry_key.set_text("");
        just_calculated_key.set(false);
    }
    glib::Propagation::Proceed

    });
    text_field.add_controller(key_controller);

    let just_calculated = calculated.clone();
    let entry = text_field.clone();

    text_field.connect_insert_text(move |_, _, _| {

        if just_calculated.get() {
            entry.set_text("");
            just_calculated.set(false);
        }
    });


    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button0.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}0", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button1.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}1", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button2.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}2", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button3.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}3", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button4.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}4", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button5.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}5", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button6.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}6", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button7.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}7", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button8.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}8", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button9.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        entry_in.set_text(&format!("{}9", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button_dot.connect_clicked(move |_| {
        if just_calculated.get() {
            entry_in.set_text("");
        }
        just_calculated.set(false);

        let current = entry_in.text();
        if !current.contains(".") {
            entry_in.set_text(&format!("{}.", current));
            entry_in.set_position(-1);
        }

    });

    let entry_in = text_field.clone();
    button_clr.connect_clicked(move |_| {
        entry_in.set_text("");
    });

    let entry_in = text_field.clone();
    button_plus.connect_clicked(move |_| {
        let current = entry_in.text();
        entry_in.set_text(&format!("{}+", current));
        entry_in.set_position(-1);

    });

    let entry_in = text_field.clone();
    button_minus.connect_clicked(move |_| {
        let current = entry_in.text();
        entry_in.set_text(&format!("{}-", current));
        entry_in.set_position(-1);
    });

    let entry_in = text_field.clone();
    button_mul.connect_clicked(move |_| {
        let current = entry_in.text();
        entry_in.set_text(&format!("{}*", current));
        entry_in.set_position(-1);
    });

    let entry_in = text_field.clone();
    button_div.connect_clicked(move |_| {
        let current = entry_in.text();
        entry_in.set_text(&format!("{}/", current));
        entry_in.set_position(-1);
    });

    let entry_in = text_field.clone();
    let just_calculated = calculated.clone();
    button_equal.connect_clicked(move |_| {
        let expr = entry_in.text();
        println!("{}",&expr);
        println!("{:?}",&evaluate(expr.as_str()));
        let result = evaluate(expr.as_str());
        let text = match result {
            Some(value) => value.to_string(),
            None => "Invalid".to_string(),
        };
        println!(" {}",&text);
        entry_in.set_text(&text);
        just_calculated.set(true);

        
    });


    window.show();
}

fn main() {
    
    let app = Application::builder()
    .application_id("com.calculator.app")
    .build();

    app.connect_activate(on_activate);

    app.run();


}
