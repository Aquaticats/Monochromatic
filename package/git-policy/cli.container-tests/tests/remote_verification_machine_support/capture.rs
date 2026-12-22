//! Captured line and stream outputs shared with production operation closures.

use std::cell::RefCell;
use std::rc::Rc;

/// A captured output pair shared with the production operations' closures.
#[derive(Default)]
pub struct CapturedOutput {
    pub report: Rc<RefCell<String>>,
    pub write: Rc<RefCell<String>>,
}

impl CapturedOutput {
    pub fn new() -> Self {
        return Self {
            report: Rc::new(RefCell::new(String::new())),
            write: Rc::new(RefCell::new(String::new())),
        };
    }

    pub fn report_closure(&self) -> Box<dyn FnMut(&str)> {
        let target = Rc::clone(&self.report);
        return Box::new(move |line: &str| {
            let mut text = target.borrow_mut();
            text.push_str(line);
            text.push('\n');
        });
    }

    pub fn write_closure(&self) -> Box<dyn FnMut(&str)> {
        let target = Rc::clone(&self.write);
        return Box::new(move |text: &str| {
            let mut output = target.borrow_mut();
            output.push_str(text);
        });
    }

    pub fn text(&self) -> (String, String) {
        return (
            self.write.borrow().clone(),
            self.report.borrow().clone(),
        );
    }
}
