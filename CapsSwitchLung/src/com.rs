use crate::winapi::Handle;
use std::ffi::c_void;

pub(crate) struct ComObject(pub(crate) Handle);

impl Drop for ComObject {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                let release: unsafe extern "system" fn(Handle) -> u32 = com_method(self.0, 2);
                release(self.0);
            }
        }
    }
}

pub(crate) unsafe fn com_method<T>(object: Handle, index: usize) -> T {
    let vtable = *(object as *mut *const c_void);
    let method = *(vtable as *const *const c_void).add(index);
    std::mem::transmute_copy(&method)
}
