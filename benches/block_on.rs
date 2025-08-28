use criterion::criterion_group;
use criterion::criterion_main;
use std::{
    pin::Pin,
    task::{Context, Poll},
};

use criterion::Criterion;

use extreme::run;
use my_block_on::block_on::block_on;

struct Yields(u32);
impl Future for Yields {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 == 0 {
            Poll::Ready(())
        } else {
            self.0 -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("yield 00", |b| b.iter(|| block_on(Yields(0))));
    c.bench_function("yield 10", |b| b.iter(|| block_on(Yields(10))));
    c.bench_function("yield 50", |b| b.iter(|| block_on(Yields(50))));

    c.bench_function("extreme yield 00", |b| b.iter(|| run(Yields(0))));
    c.bench_function("extreme yield 10", |b| b.iter(|| run(Yields(10))));
    c.bench_function("extreme yield 50", |b| b.iter(|| run(Yields(50))));

    c.bench_function("futures yield 00", |b| {
        b.iter(|| futures::executor::block_on(Yields(0)))
    });
    c.bench_function("futures yield 10", |b| {
        b.iter(|| futures::executor::block_on(Yields(10)))
    });
    c.bench_function("futures yield 50", |b| {
        b.iter(|| futures::executor::block_on(Yields(50)))
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
