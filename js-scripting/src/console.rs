use boa_engine::{gc::Tracer, Context, Finalize, JsResult, Trace};
use boa_runtime::{ConsoleState, Logger};
use std::{cell::RefCell, rc::Rc};
use std::fmt::Write;

#[derive(Default, Clone)]
pub struct CollectableConsole {
    output: Rc<RefCell<String>>,
}

impl CollectableConsole {
    pub fn log_str(&self, level: &'static str, msg: &str) {
        writeln!(self.output.borrow_mut(), "{}: {}", level, msg).ok();
    }
    
    pub fn take(&self) -> String {
        self.output.take()
    }
}

#[expect(unsafe_code)]
unsafe impl Trace for CollectableConsole {
    unsafe fn trace(&self, _tracer: &mut Tracer) {}
    unsafe fn trace_non_roots(&self) {}
    fn run_finalizer(&self) {}
}

impl Finalize for CollectableConsole {}

impl Logger for CollectableConsole {
    fn log(&self, msg: String, _state: &ConsoleState, _context: &mut Context) -> JsResult<()> {
        self.log_str("log", &msg);
        Ok(())
    }

    fn info(&self, msg: String, _state: &ConsoleState, _context: &mut Context) -> JsResult<()> {
        self.log_str("info", &msg);
        Ok(())
    }

    fn warn(&self, msg: String, _state: &ConsoleState, _context: &mut Context) -> JsResult<()> {
        self.log_str("warn", &msg);
        Ok(())
    }

    fn error(&self, msg: String, _state: &ConsoleState, _context: &mut Context) -> JsResult<()> {
        self.log_str("error", &msg);
        Ok(())
    }
}
