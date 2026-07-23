use crate::arena::{Arena, Handle};
use std::{collections::HashMap, rc::Rc};

/// Quick type aliast to make the `Symbols` code a little clearer.
type Bytes = Rc<[u8]>;

#[derive(Debug, Clone, Copy)]
/// Represents an interned symbol living inside the `Symbols` struct. To access symbol names, index into the `Symbols`
/// struct with this.
pub struct Symbol(Handle<Bytes>);

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Default)]
pub struct Symbols {
    bytes: Arena<Bytes>,
    lookup: HashMap<Bytes, Symbol>,
}

impl Symbols {
    /// Interns a new string and returns a handle to it. If the string already exists, it will just return the handle
    /// to the pre-existing string without interning.
    pub fn insert(&mut self, bytes: &[u8]) -> Symbol {
        // check if this string already exists
        if let Some(symbol) = self.lookup.get(bytes) {
            return *symbol;
        }

        let rc_bytes: Rc<[u8]> = Rc::from(bytes);
        let handle = self.bytes.push(rc_bytes.clone());
        let symbol = Symbol(handle);
        self.lookup.insert(rc_bytes, symbol);

        symbol
    }

    /// Returns the bytes pointed to be `Symbol`.
    pub fn get(&self, sym: Symbol) -> &[u8] {
        self.bytes[sym.0].as_ref()
    }
}
