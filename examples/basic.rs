use std::fmt::Display;

use impl_trait_alias::impl_trait_alias;

#[impl_trait_alias]
pub trait FutureIter<Err>
where
    Self: Future<Output = Result<Self::FutOut, Err>>,
    (): Copy,
{
    type FutOut: Iterator<Item: Display>;
}

fn get() -> impl FutureIter<String> {
    async { Ok([123].into_iter()) }
}

fn main() {
    let _ = async {
        let mut a = get().await.unwrap();
        // a: impl Iterator<Item: Display>
        println!("{}", a.next().unwrap());
    };
}
