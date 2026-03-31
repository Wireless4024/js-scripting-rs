use boa_engine::{
    js_string, native_function::NativeFunctionPointer, object::{builtins::JsProxy, FunctionObjectBuilder}, property::Attribute, Context, JsObject, JsResult,
    JsString,
    JsValue,
    NativeFunction,
};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Default)]
pub struct ProvidedJsContext<'a> {
    context: HashMap<&'a str, &'a dyn ContextValue>,
}

impl<'a> ProvidedJsContext<'a> {
    pub fn put(&mut self, key: &'a str, value: &'a dyn ContextValue) {
        self.context.insert(key, value);
    }

    pub fn register_global(&self, ctx: &'a mut Context) -> JsResult<()> {
        for (key, value) in &self.context {
            if let Some(js_value) = value.js_value_repr(ctx) {
                let js_value = js_value?;
                return ctx.register_global_property(JsString::from(*key), js_value, Attribute::default());
            } else {
                let value = dyn_js_value_repr(*value, ctx)?;
                ctx.register_global_property(JsString::from(*key), value, Attribute::default())?;
            }
        }
        Ok(())
    }
}

pub trait ContextValue {
    fn js_value_repr<'a>(&'a self, _ctx: &'a mut Context) -> Option<JsResult<JsValue>> {
        None
    }
    fn keys(&self) -> Vec<&str> {
        vec![]
    }
    fn value(&self, _key: &str) -> &dyn ContextValue {
        &()
    }
    fn set(&mut self, _key: &str, _value: &JsValue, _ctx: &mut Context) -> JsResult<JsValue> {
        Ok(JsValue::undefined())
    }
    fn replace(&mut self, _new_value: &JsValue, _ctx: &mut Context) -> JsResult<JsValue> {
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> serde_json::Value {
        serde_json::Value::Null
    }
}

impl<T: ContextValue> ContextValue for &T {
    fn js_value_repr<'a>(&'a self, ctx: &'a mut Context) -> Option<JsResult<JsValue>> {
        (*self).js_value_repr(ctx)
    }
    fn keys(&self) -> Vec<&str> {
        (*self).keys()
    }
    fn value(&self, key: &str) -> &dyn ContextValue {
        (*self).value(key)
    }
    fn set(&mut self, key: &str, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        let this = &raw const **self;
        unsafe {
            let value = &mut *(this as *mut T);
            value.set(key, new_value, ctx)
        }
    }
    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        let this = &raw const **self;
        unsafe {
            let value = &mut *(this as *mut T);
            value.replace(new_value, ctx)
        }
    }
    fn to_json(&self) -> Value {
        (*self).to_json()
    }
}

fn dyn_js_value_repr(value: &dyn ContextValue, ctx: &mut Context) -> JsResult<JsValue> {
    let obj = JsObject::default(ctx.intrinsics());
    let pointer_addr = unsafe { std::mem::transmute::<&dyn ContextValue, RawDynPointer>(value) };
    obj.set(js_string!("_pointer_1_"), pointer_addr.0[0], false, ctx)?;
    obj.set(js_string!("_pointer_2_"), pointer_addr.0[1], false, ctx)?;
    obj.set(js_string!("_pointer_3_"), pointer_addr.0[2], false, ctx)?;
    obj.set(js_string!("_pointer_4_"), pointer_addr.0[3], false, ctx)?;
    #[repr(align(8))]
    struct RawDynPointer([i32; 4]);
    let proxy = JsProxy::builder(obj);
    let proxy = proxy
        .get(NativeFunctionPointer::from(move |_, arg, ctx| {
            let obj = arg[0].as_object().unwrap();
            let pointer_1 = obj.get(js_string!("_pointer_1_"), ctx)?.as_i32().unwrap();
            let pointer_2 = obj.get(js_string!("_pointer_2_"), ctx)?.as_i32().unwrap();
            let pointer_3 = obj.get(js_string!("_pointer_3_"), ctx)?.as_i32().unwrap();
            let pointer_4 = obj.get(js_string!("_pointer_4_"), ctx)?.as_i32().unwrap();
            let pointer = RawDynPointer([pointer_1, pointer_2, pointer_3, pointer_4]);
            let pointer = unsafe { std::mem::transmute::<RawDynPointer, &dyn ContextValue>(pointer) };

            let key = arg[1].as_string().unwrap_or_default().to_std_string_lossy();
            if key == "toJSON" {
                let json = pointer.to_json();
                let f = FunctionObjectBuilder::new(ctx.realm(), unsafe {
                    NativeFunction::from_closure(move |_, _, ctx| {
                        Ok(JsValue::from_json(&json, ctx).unwrap_or(JsValue::undefined()))
                    })
                })
                .build();
                return Ok(f.into());
            }
            let value = pointer.value(&key);

            value.js_value_repr(ctx).unwrap_or(Ok(JsValue::undefined()))
        }))
        .set(NativeFunctionPointer::from(move |_, arg, ctx| {
            let obj = arg[0].as_object().unwrap();
            let pointer_1 = obj.get(js_string!("_pointer_1_"), ctx)?.as_i32().unwrap();
            let pointer_2 = obj.get(js_string!("_pointer_2_"), ctx)?.as_i32().unwrap();
            let pointer_3 = obj.get(js_string!("_pointer_3_"), ctx)?.as_i32().unwrap();
            let pointer_4 = obj.get(js_string!("_pointer_4_"), ctx)?.as_i32().unwrap();
            let pointer = RawDynPointer([pointer_1, pointer_2, pointer_3, pointer_4]);
            // don't care, if set available, pointer is mutable 🤷
            let pointer = unsafe { std::mem::transmute::<RawDynPointer, &mut dyn ContextValue>(pointer) };

            let key = arg[1].as_string().unwrap().to_std_string_lossy();
            let value = &arg[2];
            pointer.set(&key, value, ctx)
        }));
    Ok(proxy.build(ctx).into())
}

impl ContextValue for () {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(JsValue::undefined()))
    }
}

impl ContextValue for &str {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(JsString::from(*self).into()))
    }
    fn to_json(&self) -> Value {
        Value::String(self.to_string())
    }
}

impl ContextValue for &String {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(JsString::from(self.as_str()).into()))
    }

    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        let raw = (&raw const **self) as *mut String;
        let s = new_value.to_string(ctx)?.to_std_string_lossy();
        unsafe {
            raw.replace(s);
        }
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> Value {
        Value::String(self.to_string())
    }
}

impl ContextValue for f64 {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(JsValue::rational(*self)))
    }
    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        *self = new_value.to_number(ctx)?;
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> Value {
        Value::from(*self)
    }
}

impl ContextValue for f32 {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(JsValue::rational(*self as f64)))
    }
    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        *self = new_value.to_number(ctx)? as f32;
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> Value {
        Value::from(*self)
    }
}

macro_rules! value_integer {
    ($($ty:ty),*) => {
        $(
            impl ContextValue for $ty {
                fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
                    Some(Ok(JsValue::new(*self as i32)))
                }
                fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
                    *self = new_value.to_number(ctx)? as _;
                    Ok(JsValue::undefined())
                }
                fn to_json(&self) -> Value {
                    Value::from(*self)
                }
            }
        )*
    };
}

value_integer!(i8, u8, i16, u16, i32, u32);

#[cfg(feature = "u64-as-bigint")]
impl ContextValue for u64 {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(boa_engine::JsBigInt::new(*self).into()))
    }
    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        if let Some(bi) = new_value.as_bigint() {
            *self = bi.to_i128() as u64;
        } else {
            *self = new_value.to_number(ctx)? as _;
        }
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> Value {
        Value::from(*self)
    }
}

#[cfg(not(feature = "u64-as-bigint"))]
impl ContextValue for u64 {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(JsValue::rational(*self as f64)))
    }
    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        *self = new_value.to_number(ctx)? as _;
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> Value {
        Value::from(*self)
    }
}

#[cfg(feature = "u64-as-bigint")]
impl ContextValue for i64 {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(boa_engine::JsBigInt::new(*self).into()))
    }
    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        if let Some(bi) = new_value.as_bigint() {
            *self = bi.to_i128() as i64;
        } else {
            *self = new_value.to_number(ctx)? as _;
        }
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> Value {
        Value::from(*self)
    }
}

#[cfg(not(feature = "u64-as-bigint"))]
impl ContextValue for i64 {
    fn js_value_repr(&self, _ctx: &mut Context) -> Option<JsResult<JsValue>> {
        Some(Ok(JsValue::rational(*self as f64)))
    }
    fn replace(&mut self, new_value: &JsValue, ctx: &mut Context) -> JsResult<JsValue> {
        *self = new_value.to_number(ctx)? as _;
        Ok(JsValue::undefined())
    }
    fn to_json(&self) -> Value {
        Value::from(*self)
    }
}
