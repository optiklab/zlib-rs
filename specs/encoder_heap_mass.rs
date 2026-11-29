use vstd::prelude::*;

verus! {

pub(crate) open spec fn fibonacci_pair(index: nat) -> (nat, nat)
    decreases index,
{
    if index == 0 {
        (0, 1)
    } else {
        let previous = fibonacci_pair((index - 1) as nat);
        (previous.1, previous.0 + previous.1)
    }
}

pub(crate) open spec fn fibonacci(index: nat) -> nat {
    fibonacci_pair(index).0
}

pub(crate) open spec fn merged_depth(left: nat, right: nat) -> nat {
    if left >= right { left + 1 } else { right + 1 }
}

pub(crate) open spec fn mass(nodes: Seq<(nat, nat)>) -> nat
    decreases nodes.len(),
{
    if nodes.len() == 0 { 0 }
    else { mass(nodes.drop_last()) + nodes.last().0 }
}

pub(crate) open spec fn valid_forest(nodes: Seq<(nat, nat)>) -> bool {
    (forall|index: int| 0 <= index < nodes.len() ==>
        fibonacci(#[trigger] nodes[index].1 + 2) <= nodes[index].0)
        && (forall|left: int, right: int| 0 <= left < nodes.len() && 0 <= right < nodes.len() ==>
            fibonacci(#[trigger] nodes[left].1 + 1) <= #[trigger] nodes[right].0)
}

pub(crate) open spec fn merge_first(nodes: Seq<(nat, nat)>) -> Seq<(nat, nat)>
    recommends nodes.len() >= 2,
{
    nodes.skip(2).push((nodes[0].0 + nodes[1].0, merged_depth(nodes[0].1, nodes[1].1)))
}

}
