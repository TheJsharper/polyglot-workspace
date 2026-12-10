#![cfg_attr(
    feature = "nightly-iterator-methods",
    feature(
        iter_advance_by,
        iter_array_chunks,
        iter_collect_into,
        iter_intersperse,
        iter_is_partitioned,
        iter_map_windows,
        iter_next_chunk,
        iter_order_by,
        iter_partition_in_place,
        iterator_try_collect,
        iterator_try_reduce,
        try_find
    )
)]

pub mod arrays_slices;
pub mod control_flows;
pub mod enums;
pub mod expressions;
pub mod functions;
pub mod modules;
pub mod structures;
pub mod tuples;
pub mod types;
