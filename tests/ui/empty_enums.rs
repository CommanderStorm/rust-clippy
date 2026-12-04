#![warn(clippy::empty_enums)]

enum Empty {}
//~^ empty_enums

mod issue15910 {
    enum NotReallyEmpty {
        #[cfg(false)]
        Hidden,
    }

    enum OneVisibleVariant {
        #[cfg(false)]
        Hidden,
        Visible,
    }

    enum CfgInsideVariant {
        Variant(#[cfg(false)] String),
    }
}

#[clippy::msrv = "1.99.0"]
mod msrv_too_low {
    enum Empty {}
}

#[clippy::msrv = "1.100.0"]
mod msrv_ok {
    enum Empty {}
    //~^ empty_enums
}

fn main() {}
