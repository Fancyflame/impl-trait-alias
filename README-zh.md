# impl-trait-alias

一个自动实现trait的宏！它会根据你定义trait的方式为所有可以实现该trait的类型实现这个trait。这是[trait-alias](https://doc.rust-lang.org/unstable-book/language-features/trait-alias.html)的增强版，是时候把你一大堆的trait bounds全部打包到一个trait里了。

## 例子

```rust
use std::fmt::Display;

use impl_trait_alias::impl_trait_alias;

#[impl_trait_alias]
pub trait FutureIter<Err>: Future<Output = Result<Self::FutOut, Err>>
where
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
```

## 限制

对于上面这个例子的Self约束部分

```rust
Future<Output = Result<Self::FutOut, Err>>
```

当你想引用自身trait的类型时，你的写法应该为

- `Self::FutOut`: 可以，因为如果有多个trait指定了FutOut会报错
- `<Self>::FutOut`: 同上
- `<Self as FutureIter<...>>::FutOut`: 可以，因为如果FutureIter中的泛型是其它值会造成无限递归

而不应该为

- `<Self as path::to::FutureIter<Err>>::FutOut`: 不能使用路径，因为无法判断这是不是当前trait
- `using_macro!(Self::FutOut)`: 不能使用宏，因为不知道宏展开后是什么代码
- `<Self as ReExported<Err>>::FutOut`: 不能用这个trait的别名

这样才能被宏识别并替换。例如原例子和下面这个都是正确的：

```rust
// Correct
pub trait FutureIter<Err>: Future<
    Output = Result<<Self as FutureIter<Err>>::FutOut, Err>
>
where
    (): Copy,
{
    type FutOut: Iterator<Item: Display>;
}
```

不过如果你不小心违反了规则也不必担心，Rust会拒绝编译你的代码。