use boa_engine::{Context, JsValue};
use js_scripting::{
    context::{ContextValue, ProvidedJsContext},
    tokio::TokioJobQueue,
    JsEngine,
};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut engine = JsEngine::<TokioJobQueue>::default();
    let mut ctx = ProvidedJsContext::default();
    let s = String::from("hello");
    let t = 69;
    let test = Test { a: &s, b: &t };
    ctx.put("x", &test);
    let out = engine
        .run_source_str_to_str(
            // language=JavaScript
            r#"console.log(x.a);x.a = "test";x.b = 20; x"#,
            &ctx,
        )
        .await;
    println!("{out}");
    println!("this should be test: {}, this should be 20: {}", s, t);
}

struct Test<'a> {
    a: &'a String,
    b: &'a u32,
}

impl<'a> ContextValue for Test<'a> {
    fn keys(&self) -> Vec<&str> {
        vec!["a", "b"]
    }
    fn value(&self, key: &str) -> &dyn ContextValue {
        match key {
            "a" => &self.a,
            "b" => &self.b,
            _ => &(),
        }
    }
    fn set(
        &mut self,
        key: &str,
        value: &JsValue,
        ctx: &mut Context,
    ) -> boa_engine::JsResult<boa_engine::value::JsValue> {
        match key {
            "a" => self.a.replace(value, ctx),
            "b" => self.b.replace(value, ctx),
            _ => Ok(boa_engine::value::JsValue::undefined()),
        }
    }
    fn to_json(&self) -> serde_json::value::Value {
        serde_json::json!({
            "a": self.a.to_json(),
            "b": self.b.to_json()
        })
    }
}
