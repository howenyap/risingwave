// Copyright 2023 RisingWave Labs
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use risingwave_common::array::ArrayBuilderImpl;
use risingwave_common::types::{DataType, Datum, DatumRef, ScalarRefImpl};

pub fn bench_bigint(c: &mut Criterion) {
    c.bench_function("bench_bigint", |b| {
        b.iter_batched(
            || ArrayBuilderImpl::with_type(1024, black_box(DataType::Int64)),
            |mut builder| {
                for _i in 0..black_box(100) {
                    let datum: i64 = black_box(3);
                    let datum: Datum = Some(datum.into());
                    builder.append_n(10, datum);
                    black_box(());
                }
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_single_append(c: &mut Criterion) {
    const ROWS: usize = 1024;
    let mut group = c.benchmark_group("single_append");
    group.throughput(Throughput::Elements(ROWS as u64));

    for (name, data_type, datum, nullable) in [
        ("bigint", DataType::Int64, ScalarRefImpl::Int64(3), false),
        (
            "nullable_bigint",
            DataType::Int64,
            ScalarRefImpl::Int64(3),
            true,
        ),
        (
            "varchar",
            DataType::Varchar,
            ScalarRefImpl::Utf8("value"),
            false,
        ),
    ] {
        let datums: Vec<DatumRef<'_>> = (0..ROWS)
            .map(|i| (!(nullable && i % 4 == 0)).then_some(datum))
            .collect();
        group.bench_function(name, |b| {
            b.iter_batched(
                || ArrayBuilderImpl::with_type(ROWS, data_type.clone()),
                |mut builder| {
                    for &datum in black_box(datums.as_slice()) {
                        builder.append(datum);
                    }
                    black_box(builder)
                },
                BatchSize::SmallInput,
            );
        });
    }
}

criterion_group!(benches, bench_bigint, bench_single_append);
criterion_main!(benches);
