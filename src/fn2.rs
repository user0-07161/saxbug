use crate::{FuncTrait, MyErrorTrait, MyErrorType};

pub struct Fn2Func;

#[derive(Debug)]
enum Fn2Error {
    Fn2Error1,
}

impl MyErrorTrait for Fn2Error {}

impl FuncTrait for Fn2Func {
    fn cool_fn() -> Result<(), MyErrorType> {
        return Err(Box::new(Fn2Error::Fn2Error1));
    }
}
