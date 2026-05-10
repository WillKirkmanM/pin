use std::ops::{Deref, DerefMut};

#[repr(transparent)]
pub struct Pin<P> {
    pointer: P,
}

pub trait Unpin {}

// Implement Unpin for standard types that are safe to move.
impl Unpin for String {}
impl<T> Unpin for Box<T> {}
// We deliberately DO NOT implement Unpin for `SelfReferential`!

impl<P: Deref> Pin<P> {
    /// Only allowed if the target implements Unpin.
    pub fn new(pointer: P) -> Pin<P>
    where
        P::Target: Unpin,
    {
        Pin { pointer }
    }

    /// Unsafe creation for types that do not implement Unpin.
    pub unsafe fn new_unchecked(pointer: P) -> Pin<P> {
        Pin { pointer }
    }

    pub fn as_ref(&self) -> Pin<&P::Target> {
        unsafe { Pin::new_unchecked(&*self.pointer) }
    }
}

impl<P: DerefMut> Pin<P> {
    /// Allows us to go from Pin<Box<T>> to Pin<&mut T>
    pub fn as_mut(&mut self) -> Pin<&mut P::Target> {
        unsafe { Pin::new_unchecked(&mut *self.pointer) }
    }

    /// Safe mutable access is only allowed if the target implements Unpin.
    pub fn get_mut(&mut self) -> &mut P::Target
    where
        P::Target: Unpin,
    {
        &mut self.pointer
    }

    /// We must promise not to move the value.
    pub unsafe fn get_unchecked_mut(&mut self) -> &mut P::Target {
        &mut self.pointer
    }
}

impl<P: Deref> Deref for Pin<P> {
    type Target = P::Target;
    fn deref(&self) -> &Self::Target {
        &self.pointer
    }
}

struct SelfReferential {
    data: String,
    self_ptr: *const String,
}

impl SelfReferential {
    fn new(data: String) -> Self {
        SelfReferential {
            data,
            self_ptr: std::ptr::null(),
        }
    }

    /// Initialises the self-pointer. Requires the struct to be pinned.
    fn init(mut this: Pin<&mut Self>) {
        let self_ptr: *const String = &this.data;

        // We use `this` instead of `self` now
        let this_mut = unsafe { this.get_unchecked_mut() };
        this_mut.self_ptr = self_ptr;
    }

    fn print_data(&self) {
        if self.self_ptr.is_null() {
            println!("Not initialised yet.");
        } else {
            let pointed_data = unsafe { &*self.self_ptr };
            println!(
                "Direct data: '{}' | Pointed-to data: '{}'",
                self.data, pointed_data
            );
        }
    }
}

fn main() {
    // 1. Create the struct and place it on the heap so its memory address is stable.
    let boxed = Box::new(SelfReferential::new("Hello, Pin mechanics!".to_string()));

    // 2. Pin the Box.
    // Since SelfReferential doesn't implement Unpin, we cannot use `Pin::new`.
    // We must use `new_unchecked` and take responsibility that we won't move it.
    let mut pinned_box = unsafe { Pin::new_unchecked(boxed) };

    // 3. Get a pinned mutable reference and initialise the self-pointer.
    SelfReferential::init(pinned_box.as_mut());

    // 4. Prove that it works and the pointer is valid.
    pinned_box.print_data();

    // If you uncomment the line below, the compiler will throw an error because
    // `SelfReferential` does not implement `Unpin`. `Pin` successfully
    // protects us from getting a safe `&mut` to move the data!
    //
    // let safe_mut_ref = pinned_box.get_mut();
}
