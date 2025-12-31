use std::fmt::Debug;

use crate::fn1::Fn1Func;
use crate::fn2::Fn2Func;

mod fn1;
mod fn2;

pub type MyErrorType = Box<dyn MyErrorTrait>;

pub trait MyErrorTrait: Debug + Send + Sync {}

pub trait FuncTrait {
    fn cool_fn() -> Result<(), MyErrorType>;
}

fn main() {
    println!("{:#?}", Fn1Func::cool_fn());
    println!("{:#?}", Fn2Func::cool_fn());
}
