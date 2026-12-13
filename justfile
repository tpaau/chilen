doc-no-all-features:
	RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps -p chilen -p chilen_widget

doc:
	RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps -p chilen -p chilen_widget --all-features

open-doc:
	RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps -p chilen -p chilen_widget --all-features --open

clippy:
	cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo clippy --workspace --all-targets --no-default-features -- -D warnings

test:
	cargo test --workspace
	cargo test --workspace --no-default-features

check:
	cargo fmt --check --all
	just clippy
	just test
	just doc-no-all-features
	just doc
	cargo deny check

loc:
	cloc src/ chilen_widget/src/

fmt:
	cargo fmt --all

clean-cache:
	rm -rf ~/.cache/chilen/

destructive-clean-data:
	just clean-cache
	rm -rf ~/.local/share/chilen/
