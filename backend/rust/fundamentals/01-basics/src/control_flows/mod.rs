pub mod if_else;
pub mod loops;
pub mod while_loops;
pub mod for_loops;
pub mod match_expressions;

pub use if_else::*;
pub use loops::{
    example_loop, example_loop_returning_value, example_nested_labeled_loops, get_average,
    get_average_from_array, get_count, get_even_count, get_even_count_from_array, get_max_from_array,
    get_max_from_array_loop, get_min_from_array, get_min_from_array_loop, get_odd_count,
    get_odd_count_from_array, get_product, get_product_from_array, get_product_from_array_loop,
    get_sum, get_sum_from_array, get_sum_from_array_loop,
};
pub use while_loops::*;
pub use for_loops::*;
pub use match_expressions::*;
