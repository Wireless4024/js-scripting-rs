use crate::{console::CollectableConsole, context::ProvidedJsContext};
use boa_engine::{
    builtins::promise::PromiseState, job::JobExecutor, js_str, optimizer::OptimizerOptions, parser::source::ReadChar, property::Attribute, Context, JsError,
    JsResult, JsValue, Source,
};
use boa_runtime::Console;
use std::{cell::RefCell, fmt::Write, rc::Rc};

pub mod console;
pub mod context;
#[cfg(feature = "tokio")]
pub mod tokio;

pub struct JsEngine<E> {
    ctx: Context,
    executor: Rc<E>,
    logger: CollectableConsole,
}

impl<E: JobExecutor + Default> Default for JsEngine<E> {
    fn default() -> Self {
        let executor = Rc::new(E::default());
        let mut ctx = Context::builder().job_executor(executor.clone()).build().unwrap();
        let logger = CollectableConsole::default();
        ctx.set_optimizer_options(OptimizerOptions::empty());
        tokio::register_tokio_executor(&mut ctx);
        let console = Console::init_with_logger(logger.clone(), &mut ctx);
        ctx.register_global_property(Console::NAME, console, Attribute::all())
            .expect("the console builtin shouldn't exist");
        Self { ctx, executor, logger }
    }
}

impl<E: JobExecutor> JsEngine<E> {
    pub async fn run_source_str(&mut self, source: impl AsRef<[u8]>, ctx: &ProvidedJsContext<'_>) -> JsResult<JsValue> {
        self.run_source(Source::from_bytes(&source), ctx).await
    }

    pub async fn run_source<C: ReadChar>(
        &mut self,
        source: Source<'_, C>,
        ctx: &ProvidedJsContext<'_>,
    ) -> JsResult<JsValue> {
        ctx.register_global(&mut self.ctx)?;
        let out = self.ctx.eval(source)?;
        let executor = self.executor.clone();
        let ctx_cell = RefCell::new(&mut self.ctx);
        executor.run_jobs_async(&ctx_cell).await?;
        let out = if let Some(promise) = out.as_promise() {
            match promise.state() {
                PromiseState::Fulfilled(value) => value,
                PromiseState::Rejected(value) => {
                    return Err(JsError::from_opaque(value));
                }
                PromiseState::Pending => unreachable!(),
            }
        } else {
            out
        };
        Ok(out)
    }

    async fn run_source_str_to_str_inner(
        &mut self,
        source: impl AsRef<[u8]>,
        ctx: &ProvidedJsContext<'_>,
    ) -> JsResult<String> {
        let out = self.run_source_str(source, ctx).await?;
        let out = if out.is_object() {
            let global = self.ctx.global_object();
            global.set(js_str!("__convert_to_string__"), out, false, &mut self.ctx)?;
            self.run_source_str("JSON.stringify(__convert_to_string__,null,2)", &ProvidedJsContext::default())
                .await?
        } else {
            out
        };
        out.to_string(&mut self.ctx).map(|v| v.to_std_string_lossy())
    }

    pub async fn run_source_str_to_str(&mut self, source: impl AsRef<[u8]>, ctx: &ProvidedJsContext<'_>) -> String {
        match self.run_source_str_to_str_inner(source, ctx).await {
            Ok(value) => {
                let mut out = self.take_console();
                out.push_str(&value);
                out
            }
            Err(err) => {
                let mut out = self.take_console();
                writeln!(out, "{err}").ok();
                out
            }
        }
    }

    pub fn take_console(&mut self) -> String {
        self.logger.take()
    }
}
