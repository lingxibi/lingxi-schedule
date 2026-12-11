/*slint::include_modules!();

// use app_error::{AppError};

/*mod json;

pub fn main_ui() {
    let ui = MainWindow::new()?;
    let ui_handle = ui.as_weak();
    ui.on_request_read_json(move || {
        let ui = ui_handle.upgrade().unwrap();

        match json::read_val(){
            Ok(content) => {
                ui.set_json_content(content.into());
            }
            Err(app_error!("error!!!!")) => {
                ui.set_json_content("error!!!".into());
            }
        }
    });
    ui.run();

}*/

pub fn main_ui(){
    MainWindow::new().unwrap().run().unwrap();
}*/