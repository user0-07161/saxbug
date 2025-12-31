use crate::{FuncTrait, MyErrorTrait, MyErrorType};

pub struct Fn1Func;

#[derive(Debug)]
enum Fn1Error {
    Fn1Error1,
}

impl MyErrorTrait for Fn1Error {}

impl FuncTrait for Fn1Func {
    fn cool_fn() -> Result<(), MyErrorType> {
        return Err(Box::new(Fn1Error::Fn1Error1));
    }
}
