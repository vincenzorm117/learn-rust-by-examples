# Learn Rust by examples

212 tiny Rust programs, in order. Each one teaches a single new thing, and builds only on the ones before it. After each section, a quiz of small coding challenges lets you test yourself. They are written for people who can already program but are new to Rust, and they use nothing beyond the standard library.

## Getting started

Install Rust from [rustup.rs](https://rustup.rs), then run a lesson by its number:

```sh
./run 1
./run 208 Ada 3    # anything after the number goes to the program
```

Without the script (on Windows, for example), use the full name:

```sh
cargo run --bin 001_hello_world
```

## How to use a lesson

1. Open the file and read the comment at the top, then the code.
2. Guess what it prints, then run it.
3. Uncomment the lines marked `ERROR`, one at a time, and read what the compiler says. Each shows a mistake that Rust catches, with its error code. `rustc --explain E0382` gives a longer explanation of a code.
4. Do the `TRY IT` exercise at the bottom.

A few programs fail on purpose, to show what failure looks like. Their top comment says so.

## Quizzes

Each section ends with a quiz, 432 challenges in all. The early quizzes have many one-line challenges, and the later ones have fewer but larger ones.

```sh
./quiz 5      # check quiz 5
./quiz 5 3    # check only challenge 3, with full details
```

1. Open the quiz file, such as `quizzes/tests/05_ownership.rs`.
2. Replace each `todo!()` with your own code. Every challenge names the lesson to go back to if you are stuck.
3. Run the quiz as often as you like. It lists each challenge as `ok`, `todo` or `FAILED`, and shows your score.

Worked answers are in `quizzes/solutions`. To start a quiz again, run `git restore quizzes/tests/05_ownership.rs`.

Without the script: `cargo test -p quizzes --test 05_ownership`

## Lessons

- [Printing](#printing) (001-008)
- [Variables](#variables) (009-016)
- [Basic types](#basic-types) (017-029)
- [Functions and control flow](#functions-and-control-flow) (030-044)
- [Ownership and borrowing](#ownership-and-borrowing) (045-059)
- [Arrays, slices and strings](#arrays-slices-and-strings) (060-072)
- [Structs](#structs) (073-081)
- [Enums and pattern matching](#enums-and-pattern-matching) (082-096)
- [Collections](#collections) (097-107)
- [Error handling](#error-handling) (108-118)
- [Modules](#modules) (119-123)
- [Generics and traits](#generics-and-traits) (124-143)
- [Lifetimes](#lifetimes) (144-149)
- [Closures](#closures) (150-156)
- [Iterators](#iterators) (157-169)
- [Smart pointers](#smart-pointers) (170-179)
- [Testing](#testing) (180-183)
- [Concurrency](#concurrency) (184-193)
- [Async](#async) (194-197)
- [Macros](#macros) (198-202)
- [Unsafe Rust](#unsafe-rust) (203-207)
- [Programs](#programs) (208-212)

### Printing

- [001](src/bin/001_hello_world.rs) Hello, world
- [002](src/bin/002_comments.rs) Comments
- [003](src/bin/003_print_placeholders.rs) Placeholders in println!
- [004](src/bin/004_inline_names.rs) Names inside placeholders
- [005](src/bin/005_debug_printing.rs) Debug printing with {:?}
- [006](src/bin/006_width_and_alignment.rs) Width and alignment
- [007](src/bin/007_precision.rs) Precision
- [008](src/bin/008_print_to_stderr.rs) eprintln! and print!

**Quiz 1:** [20 challenges](quizzes/tests/01_printing.rs) ([answers](quizzes/solutions/01_printing.rs))

### Variables

- [009](src/bin/009_let.rs) Creating variables with let
- [010](src/bin/010_immutable_by_default.rs) Variables are immutable by default
- [011](src/bin/011_mut.rs) Opting in to change with mut
- [012](src/bin/012_shadowing.rs) Reusing a name: shadowing
- [013](src/bin/013_type_annotations.rs) Writing types explicitly
- [014](src/bin/014_const.rs) Constants
- [015](src/bin/015_static.rs) Statics
- [016](src/bin/016_unused_variables.rs) Unused variables and underscores

**Quiz 2:** [20 challenges](quizzes/tests/02_variables.rs) ([answers](quizzes/solutions/02_variables.rs))

### Basic types

- [017](src/bin/017_integer_types.rs) Integer types
- [018](src/bin/018_integer_literals.rs) Ways to write integers
- [019](src/bin/019_integer_division.rs) Integer division and remainder
- [020](src/bin/020_floats.rs) Floating-point numbers
- [021](src/bin/021_bool.rs) Booleans
- [022](src/bin/022_char.rs) Characters
- [023](src/bin/023_as_casts.rs) Converting numbers with as
- [024](src/bin/024_overflow.rs) Integer overflow panics
- [025](src/bin/025_checked_math.rs) checked\_add: detecting overflow
- [026](src/bin/026_wrapping_and_saturating.rs) Choosing what overflow does
- [027](src/bin/027_bit_operations.rs) Bit operations
- [028](src/bin/028_tuples.rs) Tuples
- [029](src/bin/029_unit.rs) The unit type ()

**Quiz 3:** [35 challenges](quizzes/tests/03_basic_types.rs) ([answers](quizzes/solutions/03_basic_types.rs))

### Functions and control flow

- [030](src/bin/030_functions.rs) Defining functions
- [031](src/bin/031_parameters.rs) Parameters
- [032](src/bin/032_return_values.rs) Return values
- [033](src/bin/033_block_expressions.rs) Blocks have values
- [034](src/bin/034_if_else.rs) if and else
- [035](src/bin/035_if_is_an_expression.rs) if produces a value
- [036](src/bin/036_loop.rs) loop and break
- [037](src/bin/037_break_with_value.rs) loop can return a value
- [038](src/bin/038_while.rs) while
- [039](src/bin/039_for_and_ranges.rs) for loops over ranges
- [040](src/bin/040_inclusive_ranges.rs) Inclusive ranges
- [041](src/bin/041_rev_and_step_by.rs) Counting down and in steps
- [042](src/bin/042_continue.rs) continue
- [043](src/bin/043_loop_labels.rs) Loop labels
- [044](src/bin/044_never_type.rs) Functions that never return

**Quiz 4:** [35 challenges](quizzes/tests/04_functions_and_flow.rs) ([answers](quizzes/solutions/04_functions_and_flow.rs))

### Ownership and borrowing

- [045](src/bin/045_scope_and_drop.rs) Values are cleaned up when their owner's scope ends
- [046](src/bin/046_string_on_the_heap.rs) What a String is made of
- [047](src/bin/047_move.rs) Assigning a String moves it
- [048](src/bin/048_clone.rs) clone makes a real copy
- [049](src/bin/049_copy_types.rs) Simple values are copied, not moved
- [050](src/bin/050_move_into_function.rs) Passing a value to a function moves it
- [051](src/bin/051_borrowing.rs) Borrowing with &
- [052](src/bin/052_references_are_read_only.rs) Shared references cannot change the value
- [053](src/bin/053_mutable_references.rs) Changing a borrowed value with &mut
- [054](src/bin/054_dereferencing.rs) Reaching the value behind a reference with \*
- [055](src/bin/055_one_mutable_borrow.rs) Only one &mut at a time
- [056](src/bin/056_shared_or_mutable.rs) Either many readers or one writer
- [057](src/bin/057_when_borrows_end.rs) A borrow ends at its last use
- [058](src/bin/058_no_dangling.rs) References can never outlive the value
- [059](src/bin/059_mem_take_and_replace.rs) Taking a value out of a &mut

**Quiz 5:** [28 challenges](quizzes/tests/05_ownership.rs) ([answers](quizzes/solutions/05_ownership.rs))

### Arrays, slices and strings

- [060](src/bin/060_arrays.rs) Arrays
- [061](src/bin/061_bounds_checks.rs) Indexing is always checked
- [062](src/bin/062_iterating_arrays.rs) Looping over an array
- [063](src/bin/063_slices.rs) Slices: a view of part of an array
- [064](src/bin/064_mutable_slices.rs) Changing data through a slice
- [065](src/bin/065_str_and_string.rs) &str and String
- [066](src/bin/066_str_parameters.rs) Prefer &str for parameters
- [067](src/bin/067_building_strings.rs) Building up text
- [068](src/bin/068_utf8.rs) Strings are UTF-8, so there is no s[0]
- [069](src/bin/069_chars_and_bytes.rs) Going through a string
- [070](src/bin/070_searching_strings.rs) Searching and splitting text
- [071](src/bin/071_parsing.rs) Turning text into values
- [072](src/bin/072_string_literals.rs) Special string literals

**Quiz 6:** [35 challenges](quizzes/tests/06_arrays_slices_strings.rs) ([answers](quizzes/solutions/06_arrays_slices_strings.rs))

### Structs

- [073](src/bin/073_structs.rs) Structs
- [074](src/bin/074_struct_mutation.rs) Changing struct fields
- [075](src/bin/075_struct_shorthand.rs) Field shorthand and update syntax
- [076](src/bin/076_tuple_and_unit_structs.rs) Tuple structs and unit structs
- [077](src/bin/077_methods.rs) Methods
- [078](src/bin/078_self_kinds.rs) &self, &mut self and self
- [079](src/bin/079_associated_functions.rs) Functions without self
- [080](src/bin/080_derive_debug.rs) Printing your own structs
- [081](src/bin/081_derive_more.rs) Deriving copying and comparing

**Quiz 7:** [20 challenges](quizzes/tests/07_structs.rs) ([answers](quizzes/solutions/07_structs.rs))

### Enums and pattern matching

- [082](src/bin/082_enums.rs) Enums
- [083](src/bin/083_enums_with_data.rs) Variants can carry data
- [084](src/bin/084_match.rs) match
- [085](src/bin/085_exhaustive_match.rs) match must cover every case
- [086](src/bin/086_or_and_range_patterns.rs) Several values in one pattern
- [087](src/bin/087_option.rs) Option: a value that may be missing
- [088](src/bin/088_option_methods.rs) Handling Option without match
- [089](src/bin/089_if_let.rs) if let
- [090](src/bin/090_while_let.rs) while let
- [091](src/bin/091_let_else.rs) let else
- [092](src/bin/092_match_guards.rs) Extra conditions in match
- [093](src/bin/093_at_bindings.rs) Naming a matched value with @
- [094](src/bin/094_destructuring.rs) Taking structures apart
- [095](src/bin/095_partial_moves.rs) Moving only some fields out
- [096](src/bin/096_enum_methods.rs) Methods on enums, and matches!

**Quiz 8:** [29 challenges](quizzes/tests/08_enums_and_patterns.rs) ([answers](quizzes/solutions/08_enums_and_patterns.rs))

### Collections

- [097](src/bin/097_vec.rs) Vec: a growable list
- [098](src/bin/098_vec_access.rs) Reading, inserting and removing
- [099](src/bin/099_iterating_vec.rs) Three ways to loop over a Vec
- [100](src/bin/100_sorting.rs) Sorting
- [101](src/bin/101_vec_bulk_edits.rs) Changing many elements at once
- [102](src/bin/102_vecdeque.rs) VecDeque: a queue
- [103](src/bin/103_hashmap.rs) HashMap: look up by key
- [104](src/bin/104_entry_api.rs) Update or insert with entry
- [105](src/bin/105_hashset.rs) HashSet: unique values
- [106](src/bin/106_btreemap.rs) BTreeMap: a sorted map
- [107](src/bin/107_binary_heap.rs) BinaryHeap: largest first

**Quiz 9:** [26 challenges](quizzes/tests/09_collections.rs) ([answers](quizzes/solutions/09_collections.rs))

### Error handling

- [108](src/bin/108_panic.rs) panic!: giving up
- [109](src/bin/109_result.rs) Result: success or an error
- [110](src/bin/110_unwrap_and_expect.rs) unwrap and expect
- [111](src/bin/111_question_mark.rs) Passing errors up with ?
- [112](src/bin/112_main_returns_result.rs) main can return a Result
- [113](src/bin/113_question_mark_on_option.rs) ? with Option
- [114](src/bin/114_converting_errors.rs) Converting between Option, Result and error types
- [115](src/bin/115_error_enums.rs) Your own error type
- [116](src/bin/116_from_for_errors.rs) Letting ? convert errors
- [117](src/bin/117_box_dyn_error.rs) Box\<dyn Error\>: any error at all
- [118](src/bin/118_collecting_results.rs) Many results at once

**Quiz 10:** [20 challenges](quizzes/tests/10_errors.rs) ([answers](quizzes/solutions/10_errors.rs))

### Modules

- [119](src/bin/119_modules.rs) Modules and pub
- [120](src/bin/120_use.rs) use: shorter paths
- [121](src/bin/121_private_fields.rs) Private struct fields
- [122](src/bin/122_module_files/main.rs) A module in its own file
- [123](src/bin/123_nested_modules/main.rs) Nested modules, super and re-exports

**Quiz 11:** [10 challenges](quizzes/tests/11_modules.rs) ([answers](quizzes/solutions/11_modules.rs))

### Generics and traits

- [124](src/bin/124_generic_functions.rs) Generic functions
- [125](src/bin/125_generic_types.rs) Generic structs
- [126](src/bin/126_traits.rs) Traits: shared behaviour
- [127](src/bin/127_trait_bounds.rs) Trait bounds
- [128](src/bin/128_where_clauses.rs) where clauses
- [129](src/bin/129_default_methods.rs) Default methods in traits
- [130](src/bin/130_impl_trait.rs) impl Trait in signatures
- [131](src/bin/131_dyn_trait.rs) dyn Trait: choosing at run time
- [132](src/bin/132_associated_types.rs) Associated types
- [133](src/bin/133_associated_consts.rs) Constants and functions on traits
- [134](src/bin/134_display.rs) Implementing Display
- [135](src/bin/135_from_and_into.rs) From and Into
- [136](src/bin/136_try_from.rs) TryFrom: conversions that can fail
- [137](src/bin/137_default.rs) Default values
- [138](src/bin/138_operator_overloading.rs) Operators are traits
- [139](src/bin/139_ordering.rs) Making types comparable
- [140](src/bin/140_supertraits.rs) Supertraits
- [141](src/bin/141_newtype.rs) The orphan rule and the newtype pattern
- [142](src/bin/142_const_generics.rs) Const generics
- [143](src/bin/143_blanket_impls.rs) Implementing a trait for every type that fits

**Quiz 12:** [26 challenges](quizzes/tests/12_generics_and_traits.rs) ([answers](quizzes/solutions/12_generics_and_traits.rs))

### Lifetimes

- [144](src/bin/144_why_lifetimes.rs) Why lifetimes exist
- [145](src/bin/145_lifetime_annotations.rs) Lifetime annotations
- [146](src/bin/146_lifetime_elision.rs) When you can leave lifetimes out
- [147](src/bin/147_lifetimes_in_structs.rs) Structs that hold references
- [148](src/bin/148_static_lifetime.rs) The 'static lifetime
- [149](src/bin/149_lifetimes_and_generics.rs) Several lifetimes, and lifetimes with generics

**Quiz 13:** [12 challenges](quizzes/tests/13_lifetimes.rs) ([answers](quizzes/solutions/13_lifetimes.rs))

### Closures

- [150](src/bin/150_closures.rs) Closures
- [151](src/bin/151_closure_capture.rs) How closures capture variables
- [152](src/bin/152_move_closures.rs) move closures
- [153](src/bin/153_fn_trait.rs) Taking a closure as a parameter: Fn
- [154](src/bin/154_fn_mut.rs) FnMut: closures that change something
- [155](src/bin/155_fn_once.rs) FnOnce: closures that can run only once
- [156](src/bin/156_returning_closures.rs) Returning and storing closures

**Quiz 14:** [16 challenges](quizzes/tests/14_closures.rs) ([answers](quizzes/solutions/14_closures.rs))

### Iterators

- [157](src/bin/157_iterator_next.rs) Iterators and next
- [158](src/bin/158_iter_kinds.rs) iter, iter\_mut and into\_iter
- [159](src/bin/159_lazy_iterators.rs) Iterators are lazy
- [160](src/bin/160_map.rs) map
- [161](src/bin/161_filter.rs) filter and filter\_map
- [162](src/bin/162_take_and_skip.rs) take, skip and endless iterators
- [163](src/bin/163_collect.rs) collect
- [164](src/bin/164_consuming_iterators.rs) Reducing to one value
- [165](src/bin/165_fold.rs) fold
- [166](src/bin/166_zip_and_chain.rs) zip, chain and enumerate
- [167](src/bin/167_flat_map.rs) flatten and flat\_map
- [168](src/bin/168_windows_and_chunks.rs) Working on groups of neighbours
- [169](src/bin/169_custom_iterator.rs) Writing your own iterator

**Quiz 15:** [35 challenges](quizzes/tests/15_iterators.rs) ([answers](quizzes/solutions/15_iterators.rs))

### Smart pointers

- [170](src/bin/170_box.rs) Box: a value on the heap
- [171](src/bin/171_recursive_types.rs) Types that contain themselves
- [172](src/bin/172_deref.rs) Deref: acting like a reference
- [173](src/bin/173_drop.rs) Drop: code that runs on cleanup
- [174](src/bin/174_rc.rs) Rc: several owners
- [175](src/bin/175_cell.rs) Cell: changing through a shared reference
- [176](src/bin/176_refcell.rs) RefCell: borrow rules checked at run time
- [177](src/bin/177_rc_refcell.rs) Rc\<RefCell\<T\>\>: shared and changeable
- [178](src/bin/178_weak.rs) Weak: references that do not own
- [179](src/bin/179_cow.rs) Cow: borrow if possible, copy if needed

**Quiz 16:** [14 challenges](quizzes/tests/16_smart_pointers.rs) ([answers](quizzes/solutions/16_smart_pointers.rs))

### Testing

- [180](src/bin/180_tests.rs) Writing a test
- [181](src/bin/181_assertions.rs) Kinds of assertion
- [182](src/bin/182_should_panic.rs) Testing for panics, and ignoring tests
- [183](src/bin/183_tests_with_result.rs) Tests that return a Result

**Quiz 17:** [8 challenges](quizzes/tests/17_testing.rs) ([answers](quizzes/solutions/17_testing.rs))

### Concurrency

- [184](src/bin/184_threads.rs) Starting a thread
- [185](src/bin/185_thread_results.rs) Getting a result from a thread
- [186](src/bin/186_move_into_threads.rs) Giving data to a thread
- [187](src/bin/187_scoped_threads.rs) Scoped threads can borrow
- [188](src/bin/188_channels.rs) Channels: sending messages between threads
- [189](src/bin/189_mutex.rs) Mutex: one thread at a time
- [190](src/bin/190_arc.rs) Arc: shared ownership across threads
- [191](src/bin/191_rwlock.rs) RwLock: many readers or one writer
- [192](src/bin/192_atomics.rs) Atomics: numbers without a lock
- [193](src/bin/193_send_and_sync.rs) Send and Sync

**Quiz 18:** [14 challenges](quizzes/tests/18_concurrency.rs) ([answers](quizzes/solutions/18_concurrency.rs))

### Async

- [194](src/bin/194_async_is_lazy.rs) async functions do nothing by themselves
- [195](src/bin/195_polling.rs) Driving a future by hand
- [196](src/bin/196_await_and_executor.rs) await, and a small executor
- [197](src/bin/197_custom_future.rs) Writing your own future

**Quiz 19:** [6 challenges](quizzes/tests/19_async.rs) ([answers](quizzes/solutions/19_async.rs))

### Macros

- [198](src/bin/198_macro_rules.rs) Writing a macro
- [199](src/bin/199_macro_arguments.rs) Macro arguments
- [200](src/bin/200_macro_repetition.rs) Repetition in macros
- [201](src/bin/201_macro_arms.rs) Macros with several patterns
- [202](src/bin/202_recursive_macros.rs) Recursive macros

**Quiz 20:** [10 challenges](quizzes/tests/20_macros.rs) ([answers](quizzes/solutions/20_macros.rs))

### Unsafe Rust

- [203](src/bin/203_raw_pointers.rs) unsafe and raw pointers
- [204](src/bin/204_unsafe_functions.rs) unsafe functions
- [205](src/bin/205_safe_wrappers.rs) Safe functions around unsafe code
- [206](src/bin/206_extern_c.rs) Calling C functions
- [207](src/bin/207_static_mut.rs) static mut, and what to use instead

**Quiz 21:** [8 challenges](quizzes/tests/21_unsafe.rs) ([answers](quizzes/solutions/21_unsafe.rs))

### Programs

- [208](src/bin/208_arguments.rs) Command-line arguments
- [209](src/bin/209_stdin.rs) Reading input
- [210](src/bin/210_files.rs) Reading and writing files
- [211](src/bin/211_exit_codes.rs) Exit codes
- [212](src/bin/212_calculator.rs) Putting it together: a calculator

**Quiz 22:** [5 challenges](quizzes/tests/22_programs.rs) ([answers](quizzes/solutions/22_programs.rs))
