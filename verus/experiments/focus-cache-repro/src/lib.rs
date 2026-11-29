use vstd::prelude::*;

verus! {

mod good {
    pub proof fn check() {
        assert(true);
    }
}

mod bad {
    pub proof fn check() {
        assert(false);
    }
}

}
