# Statistical Probability and Return Analysis in Rust

The `au-probability-analysis` library provides a lightweight mathematical framework for examining discrete probability distributions, expected returns and statistical variance. Written in Rust without external dependencies, it supports educational research into probability models and financial risk.

The library focuses on theoretical calculations rather than predictions of individual outcomes. Its functions can be applied to simplified gaming models, academic exercises and other experiments involving discrete random variables.

## Mathematical Foundations of Expected Return

Expected value describes the weighted average of possible outcomes within a defined probability distribution. Each outcome is multiplied by its corresponding probability, and the resulting values are combined.

In a simplified model involving an A$1 stake, a probability of 0.48 for an A$2 payout and 0.52 for a zero payout produces an expected return of A$0.96. This corresponds to a theoretical return to player (RTP) of 96%.

Such calculations describe long-term mathematical expectations rather than guaranteed financial results. Individual observations can differ substantially from theoretical averages.

The library validates probability distributions before performing calculations. Input probabilities must be non-negative, finite and collectively equal to one within a small numerical tolerance.

## Australian Gaming Research and Statistical Context

Electronic gaming machine research in Australia frequently involves concepts such as theoretical return, payout frequency and volatility. These measurements describe different characteristics of a probability model and should not be treated as interchangeable.

Researchers examining consumer-facing terminology associated with [Australian pokies](https://ausslots.com/) should distinguish descriptive industry language from independently verifiable mathematical assumptions. External information does not replace validated probability distributions or regulatory documentation.

Australian regulatory conditions also distinguish land-based gaming machines from online casino services. The provision of online casino games to customers in Australia is generally prohibited under federal interactive gambling legislation.

The library operates independently of commercial gaming platforms and does not provide gambling services, external data collection or outcome prediction.

## Installation and Library Functions

Add `au-probability-analysis` to a Rust project's Cargo dependencies using version `0.1.0`.

The public interface provides three principal functions:

- `expected_value` calculates the weighted mean of a discrete probability distribution.
- `variance` measures the expected squared deviation from the distribution mean.
- `theoretical_rtp` expresses the expected payout as a percentage of a specified stake.

Each function returns an optional numerical result. Invalid probability distributions or unsuitable stake values return `None`, allowing applications to handle incorrect inputs explicitly.

The dependency-free implementation reduces external software requirements and makes the underlying calculations easier to inspect.

## Statistical Limitations and Responsible Interpretation

Variance is particularly important when comparing distributions with similar expected returns. Two mathematical models can share the same mean while exhibiting substantially different levels of uncertainty.

A theoretical RTP of 96% does not imply that every participant receives 96% of their expenditure. Actual outcomes depend on the probability distribution and the number of observations. Short-term losses may be considerably greater than the theoretical average.

The simplified models supported by this library do not reproduce the complete mechanics of commercial gaming machines. They should not be used to establish the fairness, regulatory compliance or financial performance of specific products.

By separating mathematical assumptions from observed behaviour, researchers can develop more transparent analytical methods. Rust provides a practical foundation for these calculations through explicit input handling and a compact implementation that supports reproducible educational research.
