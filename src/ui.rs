slint::include_modules!();

pub fn main_ui() {
    MainWindow::new()
    .expect("Cloud not create window")
    .run();
}