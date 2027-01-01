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
\alias{rm_check}
\alias{rm_first_passing}
\alias{rm_x_bin}
\alias{rm_error_bin}
\alias{rm_parse_expect}
\alias{rm_parse_table}
\alias{rm_read_file}
\alias{rm_write_repr_f64}
\alias{rm_write_summary}
\alias{rm_write_markdown}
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
rm_check(tolerance, expected, got)
rm_first_passing(tiers, expected, got)
rm_x_bin(axis, bins, x)
rm_error_bin(bins, ulps)
rm_parse_expect(text)
rm_parse_table(text)
rm_read_file(path)
rm_write_repr_f64(x)
rm_write_summary(score)
rm_write_markdown(title, score)
}
\arguments{
\item{x, a, b, expected, got, oracle}{A single number, or a numeric vector for the vector functions.}
\item{text, path, title}{A single string.}
\item{tolerance, tiers}{A tolerance list, or a list of tolerance lists. Kind 0L uses numeric abs and rel fields; kind 1L uses a decimal text ulps field.}
\item{axis, from}{An axis list with integer kind (0L linear, 1L log10) and numeric lo and hi.}
\item{bins}{A nonnegative whole numeric bin count.}
\item{ulps}{An unsigned decimal integer text, or NA for no distance.}
\item{cases, from_cases}{Histogram lists with numeric x and character ulps vectors.}
\item{num, den}{Unsigned decimal integer texts for a quantile rank.}
\item{score}{A list with three tiers, an axis, and cases. Score cases have equal length numeric index, input, expected and got vectors. Indices count from 1; the returned report uses core indices counted from 0.}
\item{sizes, errors}{Numeric vectors of the same length.}
}
\value{Table counts are a named numeric vector. Expectation and input bin results are named lists. Text readers and writers return one string. Other results are a number, a logical, a string, or a numeric vector of two numbers (value and position counted from 1; exponent and intercept for \code{rm_growth_fit}).}
\examples{
rm_abs_error(1, 1.25)
rm_l2_norm(c(3, 4))
}
