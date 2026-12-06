//! Shared checks for the fuzz targets.

use std::fmt::Debug;

use xim_parser::{XimRead, XimWrite};

/// Whatever `T` reads from `data` must write back exactly as `size()` says and read
/// back equal.
///
/// - `write()` touches every byte below `size()` and none at or above it. This is
///   checked by writing into two buffers prefilled with different bytes (0xAA, 0x55):
///   a byte `write()` touched is equal in both, an untouched one is not. A write past
///   the end of the buffer (`size() + 8`) panics on the slice index, which is a
///   finding as well.
/// - Reading the written bytes gives `Ok` and a value equal to the first one.
pub fn check_roundtrip<T>(data: &[u8])
where
    T: XimRead + XimWrite + PartialEq + Debug,
{
    let Ok(v) = xim_parser::read::<T>(data) else {
        return;
    };

    let size = v.size();
    let mut a = vec![0xAAu8; size + 8];
    let mut b = vec![0x55u8; size + 8];
    xim_parser::write(&v, &mut a);
    xim_parser::write(&v, &mut b);

    for (i, (x, y)) in a.iter().zip(&b).enumerate() {
        let touched = x == y;
        if i < size {
            assert!(
                touched,
                "write() left byte {i} untouched, but size() is {size}: {v:?}"
            );
        } else {
            assert!(
                !touched,
                "write() wrote byte {i}, past size() {size}: {v:?}"
            );
        }
    }

    match xim_parser::read::<T>(&a[..size]) {
        Ok(again) => assert!(
            again == v,
            "read(write(v)) != v: {v:?} became {again:?} through {:02x?}",
            &a[..size]
        ),
        Err(e) => panic!(
            "read(write(v)) failed with {e:?}: {v:?} written as {:02x?}",
            &a[..size]
        ),
    }
}
