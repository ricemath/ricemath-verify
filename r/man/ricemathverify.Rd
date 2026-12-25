\name{ricemathverify}
\alias{ricemathverify}
\alias{rm_class}
\alias{rm_class_match}
\alias{rm_abs_error}
\alias{rm_rel_error}
\alias{rm_ulp_distance}
\alias{rm_ulp_size}
\alias{rm_ulp_error}
\alias{rm_signed_ulp_error}
\alias{rm_parse_f64}
\alias{rm_min_abs}
\alias{rm_min_rel}
\alias{rm_l2_norm}
\alias{rm_l1_norm}
\alias{rm_rel_l2_error}
\alias{rm_rel_max_error}
\alias{rm_rel_l1_error}
\alias{rm_max_abs_error}
\alias{rm_max_ulp_error}
\alias{rm_max_ulp_distance}
\alias{rm_merge_histograms}
\alias{rm_histogram_total}
\alias{rm_error_quantile}
\alias{rm_growth_fit}
\alias{rm_version}
\title{Measure the error of floating-point results}
\description{Functions that measure how far a computed number is from the correct number.
Each function calls the C library of ricemath-verify. A call with input that the library
rejects raises an R error; the R session goes on.}
\usage{
rm_class(x)
rm_class_match(expected, got)
rm_abs_error(expected, got)
rm_rel_error(expected, got)
rm_ulp_distance(a, b)
rm_ulp_size(x)
rm_ulp_error(oracle, got)
rm_signed_ulp_error(oracle, got)
rm_parse_f64(text)
rm_min_abs(expected, got)
rm_min_rel(expected, got)
rm_l2_norm(x)
rm_l1_norm(x)
rm_rel_l2_error(expected, got)
rm_rel_max_error(expected, got)
rm_rel_l1_error(expected, got)
rm_max_abs_error(expected, got)
rm_max_ulp_error(oracle, got)
rm_max_ulp_distance(expected, got)
rm_merge_histograms(axis, cases, from, from_cases)
rm_histogram_total(axis, cases)
rm_error_quantile(axis, cases, num, den)
rm_growth_fit(sizes, errors)
rm_version()
}
\arguments{
\item{x, a, b, expected, got, oracle}{A single number, or a numeric vector for the vector functions.}
\item{text}{A single string.}
\item{sizes, errors}{Numeric vectors of the same length.}
}
\value{A number, a logical, a string, or a numeric vector of two numbers (value and position counted from 1; exponent and intercept for \code{rm_growth_fit}).}
\examples{
rm_abs_error(1, 1.25)
rm_l2_norm(c(3, 4))
}
