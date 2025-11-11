// benchmark tests using Criterion
use criterion::{criterion_group, criterion_main, Criterion, black_box};
use rust_code_organizing::utils::{format_name, format_name_proper, is_valid_name};
use rust_code_organizing::api::process_internal;

fn bench_format_name(c: &mut Criterion) {
	c.bench_function("format_name simple", |b| {
		b.iter(|| {
			let s = format_name(black_box("john"), black_box("doe"));
			black_box(s);
		})
	});
}

fn bench_format_name_proper(c: &mut Criterion) {
	c.bench_function("format_name_proper proper-case", |b| {
		b.iter(|| {
			let s = format_name_proper(black_box("john"), black_box("doe"));
			black_box(s);
		})
	});
}

fn bench_is_valid_name(c: &mut Criterion) {
	c.bench_function("is_valid_name check", |b| {
		b.iter(|| {
			let v = is_valid_name(black_box("Jane Doe"));
			black_box(v);
		})
	});
}

fn bench_process_internal(c: &mut Criterion) {
	c.bench_function("process_internal upper", |b| {
		b.iter(|| {
			let s = process_internal(black_box("abcXYZ"));
			black_box(s);
		})
	});
}

criterion_group!(
	name = benches;
	config = Criterion::default();
	targets = bench_format_name, bench_format_name_proper, bench_is_valid_name, bench_process_internal
);
criterion_main!(benches);


