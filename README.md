# Learn Rust by examples

212 tiny Rust programs, in order. Each one teaches a single new thing, and builds only on the ones before it. After each section, a quiz of small coding challenges lets you test yourself. They are written for people who can already program but are new to Rust, and they use nothing beyond the standard library.

After the core course come optional [bonus modules](#bonus-modules) (lessons 213 and up): how rustc and Cargo build and link programs, more of the standard library, libraries that come with macOS, and popular crates.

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

## Layout

Each section has its own folder, holding its lessons in order, followed by its quiz and the worked answers:

```text
01_printing/
    001_hello_world.rs
    ...
    008_print_to_stderr.rs
    quiz.rs            # ./quiz 1
    quiz_answers.rs
02_variables/
...
```

## How to use a lesson

1. Open the file and read the comment at the top, then the code.
2. Guess what it prints, then run it.
3. Uncomment the lines marked `ERROR`, one at a time, and read what the compiler says. Each shows a mistake that Rust catches, with its error code. `rustc --explain E0382` gives a longer explanation of a code.
4. Do the `TRY IT` exercise at the bottom.

A few programs fail on purpose, to show what failure looks like. Their top comment says so.

## Quizzes

Each section ends with a quiz, 544 challenges in all. The early quizzes have many one-line challenges, and the later ones have fewer but larger ones.

```sh
./quiz 5      # check quiz 5
./quiz 5 3    # check only challenge 3, with full details
```

1. Open the quiz file in the section folder, such as `05_ownership/quiz.rs`.
2. Replace each `todo!()` with your own code. Every challenge names the lesson to go back to if you are stuck.
3. Run the quiz as often as you like. It lists each challenge as `ok`, `todo` or `FAILED`, and shows your score.

Worked answers are next to each quiz, in `quiz_answers.rs`. To start a quiz again, run `git restore 05_ownership/quiz.rs`.

Without the script: `cargo test --test 05_ownership`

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
- [Bonus modules](#bonus-modules) (213 and up)

### Printing

- [001](01_printing/001_hello_world.rs) Hello, world
- [002](01_printing/002_comments.rs) Comments
- [003](01_printing/003_print_placeholders.rs) Placeholders in println!
- [004](01_printing/004_inline_names.rs) Names inside placeholders
- [005](01_printing/005_debug_printing.rs) Debug printing with {:?}
- [006](01_printing/006_width_and_alignment.rs) Width and alignment
- [007](01_printing/007_precision.rs) Precision
- [008](01_printing/008_print_to_stderr.rs) eprintln! and print!

**Quiz 1:** [20 challenges](01_printing/quiz.rs) ([answers](01_printing/quiz_answers.rs))

### Variables

- [009](02_variables/009_let.rs) Creating variables with let
- [010](02_variables/010_immutable_by_default.rs) Variables are immutable by default
- [011](02_variables/011_mut.rs) Opting in to change with mut
- [012](02_variables/012_shadowing.rs) Reusing a name: shadowing
- [013](02_variables/013_type_annotations.rs) Writing types explicitly
- [014](02_variables/014_const.rs) Constants
- [015](02_variables/015_static.rs) Statics
- [016](02_variables/016_unused_variables.rs) Unused variables and underscores

**Quiz 2:** [20 challenges](02_variables/quiz.rs) ([answers](02_variables/quiz_answers.rs))

### Basic types

- [017](03_basic_types/017_integer_types.rs) Integer types
- [018](03_basic_types/018_integer_literals.rs) Ways to write integers
- [019](03_basic_types/019_integer_division.rs) Integer division and remainder
- [020](03_basic_types/020_floats.rs) Floating-point numbers
- [021](03_basic_types/021_bool.rs) Booleans
- [022](03_basic_types/022_char.rs) Characters
- [023](03_basic_types/023_as_casts.rs) Converting numbers with as
- [024](03_basic_types/024_overflow.rs) Integer overflow panics
- [025](03_basic_types/025_checked_math.rs) checked\_add: detecting overflow
- [026](03_basic_types/026_wrapping_and_saturating.rs) Choosing what overflow does
- [027](03_basic_types/027_bit_operations.rs) Bit operations
- [028](03_basic_types/028_tuples.rs) Tuples
- [029](03_basic_types/029_unit.rs) The unit type ()

**Quiz 3:** [35 challenges](03_basic_types/quiz.rs) ([answers](03_basic_types/quiz_answers.rs))

### Functions and control flow

- [030](04_functions_and_flow/030_functions.rs) Defining functions
- [031](04_functions_and_flow/031_parameters.rs) Parameters
- [032](04_functions_and_flow/032_return_values.rs) Return values
- [033](04_functions_and_flow/033_block_expressions.rs) Blocks have values
- [034](04_functions_and_flow/034_if_else.rs) if and else
- [035](04_functions_and_flow/035_if_is_an_expression.rs) if produces a value
- [036](04_functions_and_flow/036_loop.rs) loop and break
- [037](04_functions_and_flow/037_break_with_value.rs) loop can return a value
- [038](04_functions_and_flow/038_while.rs) while
- [039](04_functions_and_flow/039_for_and_ranges.rs) for loops over ranges
- [040](04_functions_and_flow/040_inclusive_ranges.rs) Inclusive ranges
- [041](04_functions_and_flow/041_rev_and_step_by.rs) Counting down and in steps
- [042](04_functions_and_flow/042_continue.rs) continue
- [043](04_functions_and_flow/043_loop_labels.rs) Loop labels
- [044](04_functions_and_flow/044_never_type.rs) Functions that never return

**Quiz 4:** [35 challenges](04_functions_and_flow/quiz.rs) ([answers](04_functions_and_flow/quiz_answers.rs))

### Ownership and borrowing

- [045](05_ownership/045_scope_and_drop.rs) Values are cleaned up when their owner's scope ends
- [046](05_ownership/046_string_on_the_heap.rs) What a String is made of
- [047](05_ownership/047_move.rs) Assigning a String moves it
- [048](05_ownership/048_clone.rs) clone makes a real copy
- [049](05_ownership/049_copy_types.rs) Simple values are copied, not moved
- [050](05_ownership/050_move_into_function.rs) Passing a value to a function moves it
- [051](05_ownership/051_borrowing.rs) Borrowing with &
- [052](05_ownership/052_references_are_read_only.rs) Shared references cannot change the value
- [053](05_ownership/053_mutable_references.rs) Changing a borrowed value with &mut
- [054](05_ownership/054_dereferencing.rs) Reaching the value behind a reference with \*
- [055](05_ownership/055_one_mutable_borrow.rs) Only one &mut at a time
- [056](05_ownership/056_shared_or_mutable.rs) Either many readers or one writer
- [057](05_ownership/057_when_borrows_end.rs) A borrow ends at its last use
- [058](05_ownership/058_no_dangling.rs) References can never outlive the value
- [059](05_ownership/059_mem_take_and_replace.rs) Taking a value out of a &mut

**Quiz 5:** [28 challenges](05_ownership/quiz.rs) ([answers](05_ownership/quiz_answers.rs))

### Arrays, slices and strings

- [060](06_arrays_slices_strings/060_arrays.rs) Arrays
- [061](06_arrays_slices_strings/061_bounds_checks.rs) Indexing is always checked
- [062](06_arrays_slices_strings/062_iterating_arrays.rs) Looping over an array
- [063](06_arrays_slices_strings/063_slices.rs) Slices: a view of part of an array
- [064](06_arrays_slices_strings/064_mutable_slices.rs) Changing data through a slice
- [065](06_arrays_slices_strings/065_str_and_string.rs) &str and String
- [066](06_arrays_slices_strings/066_str_parameters.rs) Prefer &str for parameters
- [067](06_arrays_slices_strings/067_building_strings.rs) Building up text
- [068](06_arrays_slices_strings/068_utf8.rs) Strings are UTF-8, so there is no s[0]
- [069](06_arrays_slices_strings/069_chars_and_bytes.rs) Going through a string
- [070](06_arrays_slices_strings/070_searching_strings.rs) Searching and splitting text
- [071](06_arrays_slices_strings/071_parsing.rs) Turning text into values
- [072](06_arrays_slices_strings/072_string_literals.rs) Special string literals

**Quiz 6:** [35 challenges](06_arrays_slices_strings/quiz.rs) ([answers](06_arrays_slices_strings/quiz_answers.rs))

### Structs

- [073](07_structs/073_structs.rs) Structs
- [074](07_structs/074_struct_mutation.rs) Changing struct fields
- [075](07_structs/075_struct_shorthand.rs) Field shorthand and update syntax
- [076](07_structs/076_tuple_and_unit_structs.rs) Tuple structs and unit structs
- [077](07_structs/077_methods.rs) Methods
- [078](07_structs/078_self_kinds.rs) &self, &mut self and self
- [079](07_structs/079_associated_functions.rs) Functions without self
- [080](07_structs/080_derive_debug.rs) Printing your own structs
- [081](07_structs/081_derive_more.rs) Deriving copying and comparing

**Quiz 7:** [20 challenges](07_structs/quiz.rs) ([answers](07_structs/quiz_answers.rs))

### Enums and pattern matching

- [082](08_enums_and_patterns/082_enums.rs) Enums
- [083](08_enums_and_patterns/083_enums_with_data.rs) Variants can carry data
- [084](08_enums_and_patterns/084_match.rs) match
- [085](08_enums_and_patterns/085_exhaustive_match.rs) match must cover every case
- [086](08_enums_and_patterns/086_or_and_range_patterns.rs) Several values in one pattern
- [087](08_enums_and_patterns/087_option.rs) Option: a value that may be missing
- [088](08_enums_and_patterns/088_option_methods.rs) Handling Option without match
- [089](08_enums_and_patterns/089_if_let.rs) if let
- [090](08_enums_and_patterns/090_while_let.rs) while let
- [091](08_enums_and_patterns/091_let_else.rs) let else
- [092](08_enums_and_patterns/092_match_guards.rs) Extra conditions in match
- [093](08_enums_and_patterns/093_at_bindings.rs) Naming a matched value with @
- [094](08_enums_and_patterns/094_destructuring.rs) Taking structures apart
- [095](08_enums_and_patterns/095_partial_moves.rs) Moving only some fields out
- [096](08_enums_and_patterns/096_enum_methods.rs) Methods on enums, and matches!

**Quiz 8:** [29 challenges](08_enums_and_patterns/quiz.rs) ([answers](08_enums_and_patterns/quiz_answers.rs))

### Collections

- [097](09_collections/097_vec.rs) Vec: a growable list
- [098](09_collections/098_vec_access.rs) Reading, inserting and removing
- [099](09_collections/099_iterating_vec.rs) Three ways to loop over a Vec
- [100](09_collections/100_sorting.rs) Sorting
- [101](09_collections/101_vec_bulk_edits.rs) Changing many elements at once
- [102](09_collections/102_vecdeque.rs) VecDeque: a queue
- [103](09_collections/103_hashmap.rs) HashMap: look up by key
- [104](09_collections/104_entry_api.rs) Update or insert with entry
- [105](09_collections/105_hashset.rs) HashSet: unique values
- [106](09_collections/106_btreemap.rs) BTreeMap: a sorted map
- [107](09_collections/107_binary_heap.rs) BinaryHeap: largest first

**Quiz 9:** [26 challenges](09_collections/quiz.rs) ([answers](09_collections/quiz_answers.rs))

### Error handling

- [108](10_errors/108_panic.rs) panic!: giving up
- [109](10_errors/109_result.rs) Result: success or an error
- [110](10_errors/110_unwrap_and_expect.rs) unwrap and expect
- [111](10_errors/111_question_mark.rs) Passing errors up with ?
- [112](10_errors/112_main_returns_result.rs) main can return a Result
- [113](10_errors/113_question_mark_on_option.rs) ? with Option
- [114](10_errors/114_converting_errors.rs) Converting between Option, Result and error types
- [115](10_errors/115_error_enums.rs) Your own error type
- [116](10_errors/116_from_for_errors.rs) Letting ? convert errors
- [117](10_errors/117_box_dyn_error.rs) Box\<dyn Error\>: any error at all
- [118](10_errors/118_collecting_results.rs) Many results at once

**Quiz 10:** [20 challenges](10_errors/quiz.rs) ([answers](10_errors/quiz_answers.rs))

### Modules

- [119](11_modules/119_modules.rs) Modules and pub
- [120](11_modules/120_use.rs) use: shorter paths
- [121](11_modules/121_private_fields.rs) Private struct fields
- [122](11_modules/122_module_files/main.rs) A module in its own file
- [123](11_modules/123_nested_modules/main.rs) Nested modules, super and re-exports

**Quiz 11:** [10 challenges](11_modules/quiz.rs) ([answers](11_modules/quiz_answers.rs))

### Generics and traits

- [124](12_generics_and_traits/124_generic_functions.rs) Generic functions
- [125](12_generics_and_traits/125_generic_types.rs) Generic structs
- [126](12_generics_and_traits/126_traits.rs) Traits: shared behaviour
- [127](12_generics_and_traits/127_trait_bounds.rs) Trait bounds
- [128](12_generics_and_traits/128_where_clauses.rs) where clauses
- [129](12_generics_and_traits/129_default_methods.rs) Default methods in traits
- [130](12_generics_and_traits/130_impl_trait.rs) impl Trait in signatures
- [131](12_generics_and_traits/131_dyn_trait.rs) dyn Trait: choosing at run time
- [132](12_generics_and_traits/132_associated_types.rs) Associated types
- [133](12_generics_and_traits/133_associated_consts.rs) Constants and functions on traits
- [134](12_generics_and_traits/134_display.rs) Implementing Display
- [135](12_generics_and_traits/135_from_and_into.rs) From and Into
- [136](12_generics_and_traits/136_try_from.rs) TryFrom: conversions that can fail
- [137](12_generics_and_traits/137_default.rs) Default values
- [138](12_generics_and_traits/138_operator_overloading.rs) Operators are traits
- [139](12_generics_and_traits/139_ordering.rs) Making types comparable
- [140](12_generics_and_traits/140_supertraits.rs) Supertraits
- [141](12_generics_and_traits/141_newtype.rs) The orphan rule and the newtype pattern
- [142](12_generics_and_traits/142_const_generics.rs) Const generics
- [143](12_generics_and_traits/143_blanket_impls.rs) Implementing a trait for every type that fits

**Quiz 12:** [26 challenges](12_generics_and_traits/quiz.rs) ([answers](12_generics_and_traits/quiz_answers.rs))

### Lifetimes

- [144](13_lifetimes/144_why_lifetimes.rs) Why lifetimes exist
- [145](13_lifetimes/145_lifetime_annotations.rs) Lifetime annotations
- [146](13_lifetimes/146_lifetime_elision.rs) When you can leave lifetimes out
- [147](13_lifetimes/147_lifetimes_in_structs.rs) Structs that hold references
- [148](13_lifetimes/148_static_lifetime.rs) The 'static lifetime
- [149](13_lifetimes/149_lifetimes_and_generics.rs) Several lifetimes, and lifetimes with generics

**Quiz 13:** [12 challenges](13_lifetimes/quiz.rs) ([answers](13_lifetimes/quiz_answers.rs))

### Closures

- [150](14_closures/150_closures.rs) Closures
- [151](14_closures/151_closure_capture.rs) How closures capture variables
- [152](14_closures/152_move_closures.rs) move closures
- [153](14_closures/153_fn_trait.rs) Taking a closure as a parameter: Fn
- [154](14_closures/154_fn_mut.rs) FnMut: closures that change something
- [155](14_closures/155_fn_once.rs) FnOnce: closures that can run only once
- [156](14_closures/156_returning_closures.rs) Returning and storing closures

**Quiz 14:** [16 challenges](14_closures/quiz.rs) ([answers](14_closures/quiz_answers.rs))

### Iterators

- [157](15_iterators/157_iterator_next.rs) Iterators and next
- [158](15_iterators/158_iter_kinds.rs) iter, iter\_mut and into\_iter
- [159](15_iterators/159_lazy_iterators.rs) Iterators are lazy
- [160](15_iterators/160_map.rs) map
- [161](15_iterators/161_filter.rs) filter and filter\_map
- [162](15_iterators/162_take_and_skip.rs) take, skip and endless iterators
- [163](15_iterators/163_collect.rs) collect
- [164](15_iterators/164_consuming_iterators.rs) Reducing to one value
- [165](15_iterators/165_fold.rs) fold
- [166](15_iterators/166_zip_and_chain.rs) zip, chain and enumerate
- [167](15_iterators/167_flat_map.rs) flatten and flat\_map
- [168](15_iterators/168_windows_and_chunks.rs) Working on groups of neighbours
- [169](15_iterators/169_custom_iterator.rs) Writing your own iterator

**Quiz 15:** [35 challenges](15_iterators/quiz.rs) ([answers](15_iterators/quiz_answers.rs))

### Smart pointers

- [170](16_smart_pointers/170_box.rs) Box: a value on the heap
- [171](16_smart_pointers/171_recursive_types.rs) Types that contain themselves
- [172](16_smart_pointers/172_deref.rs) Deref: acting like a reference
- [173](16_smart_pointers/173_drop.rs) Drop: code that runs on cleanup
- [174](16_smart_pointers/174_rc.rs) Rc: several owners
- [175](16_smart_pointers/175_cell.rs) Cell: changing through a shared reference
- [176](16_smart_pointers/176_refcell.rs) RefCell: borrow rules checked at run time
- [177](16_smart_pointers/177_rc_refcell.rs) Rc\<RefCell\<T\>\>: shared and changeable
- [178](16_smart_pointers/178_weak.rs) Weak: references that do not own
- [179](16_smart_pointers/179_cow.rs) Cow: borrow if possible, copy if needed

**Quiz 16:** [14 challenges](16_smart_pointers/quiz.rs) ([answers](16_smart_pointers/quiz_answers.rs))

### Testing

- [180](17_testing/180_tests.rs) Writing a test
- [181](17_testing/181_assertions.rs) Kinds of assertion
- [182](17_testing/182_should_panic.rs) Testing for panics, and ignoring tests
- [183](17_testing/183_tests_with_result.rs) Tests that return a Result

**Quiz 17:** [8 challenges](17_testing/quiz.rs) ([answers](17_testing/quiz_answers.rs))

### Concurrency

- [184](18_concurrency/184_threads.rs) Starting a thread
- [185](18_concurrency/185_thread_results.rs) Getting a result from a thread
- [186](18_concurrency/186_move_into_threads.rs) Giving data to a thread
- [187](18_concurrency/187_scoped_threads.rs) Scoped threads can borrow
- [188](18_concurrency/188_channels.rs) Channels: sending messages between threads
- [189](18_concurrency/189_mutex.rs) Mutex: one thread at a time
- [190](18_concurrency/190_arc.rs) Arc: shared ownership across threads
- [191](18_concurrency/191_rwlock.rs) RwLock: many readers or one writer
- [192](18_concurrency/192_atomics.rs) Atomics: numbers without a lock
- [193](18_concurrency/193_send_and_sync.rs) Send and Sync

**Quiz 18:** [14 challenges](18_concurrency/quiz.rs) ([answers](18_concurrency/quiz_answers.rs))

### Async

- [194](19_async/194_async_is_lazy.rs) async functions do nothing by themselves
- [195](19_async/195_polling.rs) Driving a future by hand
- [196](19_async/196_await_and_executor.rs) await, and a small executor
- [197](19_async/197_custom_future.rs) Writing your own future

**Quiz 19:** [6 challenges](19_async/quiz.rs) ([answers](19_async/quiz_answers.rs))

### Macros

- [198](20_macros/198_macro_rules.rs) Writing a macro
- [199](20_macros/199_macro_arguments.rs) Macro arguments
- [200](20_macros/200_macro_repetition.rs) Repetition in macros
- [201](20_macros/201_macro_arms.rs) Macros with several patterns
- [202](20_macros/202_recursive_macros.rs) Recursive macros

**Quiz 20:** [10 challenges](20_macros/quiz.rs) ([answers](20_macros/quiz_answers.rs))

### Unsafe Rust

- [203](21_unsafe/203_raw_pointers.rs) unsafe and raw pointers
- [204](21_unsafe/204_unsafe_functions.rs) unsafe functions
- [205](21_unsafe/205_safe_wrappers.rs) Safe functions around unsafe code
- [206](21_unsafe/206_extern_c.rs) Calling C functions
- [207](21_unsafe/207_static_mut.rs) static mut, and what to use instead

**Quiz 21:** [8 challenges](21_unsafe/quiz.rs) ([answers](21_unsafe/quiz_answers.rs))

### Programs

- [208](22_programs/208_arguments.rs) Command-line arguments
- [209](22_programs/209_stdin.rs) Reading input
- [210](22_programs/210_files.rs) Reading and writing files
- [211](22_programs/211_exit_codes.rs) Exit codes
- [212](22_programs/212_calculator.rs) Putting it together: a calculator

**Quiz 22:** [5 challenges](22_programs/quiz.rs) ([answers](22_programs/quiz_answers.rs))

## Bonus modules

Optional sections that go beyond the core course. Take them in any order once you have finished it. Sections marked *(macOS)* call libraries that come with macOS through `extern "C"` (lesson 206); on other systems their lessons only print a notice, and their quizzes have no tests. Sections marked *(crates)* use popular libraries from [crates.io](https://crates.io), which Cargo downloads the first time you build one of them. They sit behind a feature called `crates`, so the rest of the course never builds them; `./run` and `./quiz` turn it on when needed, and without the scripts you add it yourself: `cargo run --features crates --bin 272_serde_basics`.

- [rustc and linking](#rustc-and-linking) (213-218)
- [Cargo and tooling](#cargo-and-tooling) (219-225)
- [Time](#time) (226-230)
- [Paths and processes](#paths-and-processes) (231-236)
- [I/O traits](#io-traits) (237-241)
- [Sync extras](#sync-extras) (242-246)
- [Networking](#networking) (247-251)
- [libSystem](#libsystem) (252-256) *(macOS)*
- [SQLite](#sqlite) (257-261) *(macOS)*
- [zlib and CommonCrypto](#zlib-and-commoncrypto) (262-266) *(macOS)*
- [CoreFoundation and Objective-C](#corefoundation-and-objective-c) (267-271) *(macOS)*
- [serde and JSON](#serde-and-json) (272-276) *(crates)*
- [tokio](#tokio) (277-281) *(crates)*
- [Popular crates](#popular-crates) (282-287) *(crates)*

### rustc and linking

- [213](23_rustc_and_linking/213_rustc_by_hand.rs) Compiling with rustc by hand
- [214](23_rustc_and_linking/214_what_the_compiler_emits.rs) What the compiler produces
- [215](23_rustc_and_linking/215_static_linking.rs) Libraries and static linking
- [216](23_rustc_and_linking/216_c_libraries.rs) Libraries that C can use
- [217](23_rustc_and_linking/217_dynamic_linking.rs) Dynamic linking
- [218](23_rustc_and_linking/218_loading_at_run_time.rs) Loading a library while running

**Quiz 23:** [8 challenges](23_rustc_and_linking/quiz.rs) ([answers](23_rustc_and_linking/quiz_answers.rs))

### Cargo and tooling

These lessons drive a small workspace, [24\_cargo\_and\_tooling/demo](24_cargo_and_tooling/demo), which you can also build yourself.

- [219](24_cargo_and_tooling/219_what_cargo_does.rs) What Cargo does for you
- [220](24_cargo_and_tooling/220_profiles.rs) Profiles: debug, release and your own
- [221](24_cargo_and_tooling/221_workspaces.rs) Packages, workspaces and path dependencies
- [222](24_cargo_and_tooling/222_features.rs) Features: optional parts of a crate
- [223](24_cargo_and_tooling/223_build_scripts.rs) Build scripts
- [224](24_cargo_and_tooling/224_docs_and_doctests.rs) Documentation and doctests
- [225](24_cargo_and_tooling/225_toolbox.rs) The everyday toolbox

**Quiz 24:** [8 challenges](24_cargo_and_tooling/quiz.rs) ([answers](24_cargo_and_tooling/quiz_answers.rs))

### Time

- [226](25_time/226_duration.rs) Duration: a length of time
- [227](25_time/227_instant.rs) Instant: measuring how long something takes
- [228](25_time/228_system_time.rs) SystemTime: the time of day
- [229](25_time/229_sleep_and_timeouts.rs) Sleeping and waiting with a time limit
- [230](25_time/230_dates_by_hand.rs) From a timestamp to a date

**Quiz 25:** [8 challenges](25_time/quiz.rs) ([answers](25_time/quiz_answers.rs))

### Paths and processes

- [231](26_paths_and_processes/231_paths.rs) Path and PathBuf
- [232](26_paths_and_processes/232_directories.rs) Working with folders
- [233](26_paths_and_processes/233_metadata.rs) Facts about files
- [234](26_paths_and_processes/234_environment.rs) The program's environment
- [235](26_paths_and_processes/235_running_programs.rs) Running other programs
- [236](26_paths_and_processes/236_pipes.rs) Talking to a running program

**Quiz 26:** [8 challenges](26_paths_and_processes/quiz.rs) ([answers](26_paths_and_processes/quiz_answers.rs))

### I/O traits

- [237](27_io_traits/237_read_and_write.rs) The Read and Write traits
- [238](27_io_traits/238_cursor_and_seek.rs) Cursor: a reader and writer in memory
- [239](27_io_traits/239_buffering.rs) Buffered reading and writing
- [240](27_io_traits/240_copy_and_adapters.rs) Copying, and combining readers
- [241](27_io_traits/241_your_own_reader_and_writer.rs) Your own readers and writers

**Quiz 27:** [8 challenges](27_io_traits/quiz.rs) ([answers](27_io_traits/quiz_answers.rs))

### Sync extras

- [242](28_sync_extras/242_once_lock.rs) OnceLock: set once, read many times
- [243](28_sync_extras/243_lazy_lock.rs) LazyLock: a static computed on first use
- [244](28_sync_extras/244_condvar.rs) Condvar: waiting until something is true
- [245](28_sync_extras/245_barrier.rs) Barrier: waiting for each other
- [246](28_sync_extras/246_bounded_channels_and_pools.rs) Bounded channels and a pool of workers

**Quiz 28:** [8 challenges](28_sync_extras/quiz.rs) ([answers](28_sync_extras/quiz_answers.rs))

### Networking

- [247](29_networking/247_addresses.rs) Addresses
- [248](29_networking/248_tcp.rs) TCP: a connection between two programs
- [249](29_networking/249_line_protocol.rs) A server for many clients, speaking in lines
- [250](29_networking/250_udp.rs) UDP: single messages
- [251](29_networking/251_http_by_hand.rs) HTTP by hand

**Quiz 29:** [8 challenges](29_networking/quiz.rs) ([answers](29_networking/quiz_answers.rs))

### libSystem

*Needs macOS.*

- [252](30_macos_libsystem/252_process_ids.rs) libSystem: the C library under std
- [253](30_macos_libsystem/253_uname.rs) C structs: uname
- [254](30_macos_libsystem/254_sysctl.rs) sysctl: asking the kernel
- [255](30_macos_libsystem/255_local_time.rs) Local time with localtime\_r and strftime
- [256](30_macos_libsystem/256_errno.rs) When C functions fail: errno

**Quiz 30:** [8 challenges](30_macos_libsystem/quiz.rs) ([answers](30_macos_libsystem/quiz_answers.rs))

### SQLite

*Needs macOS.*

- [257](31_macos_sqlite/257_open_and_close.rs) SQLite: opening a database
- [258](31_macos_sqlite/258_exec.rs) Running SQL with sqlite3\_exec
- [259](31_macos_sqlite/259_prepared_statements.rs) Prepared statements and parameters
- [260](31_macos_sqlite/260_reading_columns.rs) Reading rows and columns
- [261](31_macos_sqlite/261_safe_wrapper.rs) A safe Rust interface to SQLite

**Quiz 31:** [8 challenges](31_macos_sqlite/quiz.rs) ([answers](31_macos_sqlite/quiz_answers.rs))

### zlib and CommonCrypto

*Needs macOS.*

- [262](32_macos_zlib_and_crypto/262_checksums.rs) zlib: checksums
- [263](32_macos_zlib_and_crypto/263_compression.rs) zlib: compressing and decompressing
- [264](32_macos_zlib_and_crypto/264_sha256.rs) CommonCrypto: SHA-256
- [265](32_macos_zlib_and_crypto/265_hmac.rs) CommonCrypto: HMAC, signing messages
- [266](32_macos_zlib_and_crypto/266_random_bytes.rs) Secure random numbers

**Quiz 32:** [8 challenges](32_macos_zlib_and_crypto/quiz.rs) ([answers](32_macos_zlib_and_crypto/quiz_answers.rs))

### CoreFoundation and Objective-C

*Needs macOS.*

- [267](33_macos_corefoundation_objc/267_cfstring.rs) CoreFoundation: CFString
- [268](33_macos_corefoundation_objc/268_cf_ownership.rs) Reference counting with Drop and Clone
- [269](33_macos_corefoundation_objc/269_cf_collections.rs) CFArray, CFDictionary and CFNumber
- [270](33_macos_corefoundation_objc/270_objc_runtime.rs) Calling Objective-C
- [271](33_macos_corefoundation_objc/271_foundation.rs) Foundation: asking macOS about itself

**Quiz 33:** [8 challenges](33_macos_corefoundation_objc/quiz.rs) ([answers](33_macos_corefoundation_objc/quiz_answers.rs))

### serde and JSON

*Uses the crates serde and serde\_json.*

- [272](34_serde_json/272_serde_basics.rs) serde: turning data into JSON and back
- [273](34_serde_json/273_serde_errors.rs) When JSON does not fit
- [274](34_serde_json/274_serde_attributes.rs) Shaping the JSON with attributes
- [275](34_serde_json/275_serde_enums.rs) Enums in JSON
- [276](34_serde_json/276_json_values.rs) JSON without a type: Value and json!

**Quiz 34:** [8 challenges](34_serde_json/quiz.rs) ([answers](34_serde_json/quiz_answers.rs))

### tokio

*Uses the crate tokio. Follows on from [Async](#async).*

- [277](35_tokio/277_tokio_main.rs) tokio: a real async runtime
- [278](35_tokio/278_tasks.rs) Tasks: tokio::spawn
- [279](35_tokio/279_select_and_timeouts.rs) select!, timeouts and intervals
- [280](35_tokio/280_async_channels.rs) Channels between tasks
- [281](35_tokio/281_async_tcp.rs) An async TCP server

**Quiz 35:** [8 challenges](35_tokio/quiz.rs) ([answers](35_tokio/quiz_answers.rs))

### Popular crates

*Uses the crates rand, regex, rayon and clap.*

- [282](36_utility_crates/282_rand.rs) rand: random numbers
- [283](36_utility_crates/283_regex.rs) regex: searching text with patterns
- [284](36_utility_crates/284_regex_captures.rs) regex: taking text apart with captures
- [285](36_utility_crates/285_rayon.rs) rayon: iterators on every core
- [286](36_utility_crates/286_clap.rs) clap: command-line arguments, the easy way
- [287](36_utility_crates/287_clap_subcommands.rs) clap: subcommands

**Quiz 36:** [8 challenges](36_utility_crates/quiz.rs) ([answers](36_utility_crates/quiz_answers.rs))
