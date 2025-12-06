A subcommand for JJ that outputs a "(±)" if there are any changes.

I use this for my [Starship](https://github.com/starship/starship) prompt
instead of `jj log`; this _should_ be faster, but I have done no benchmarks. The
difference is imperceptible for small codebases, but somewhat noticeable for
larger ones.

Now, I say "subcommand" because this is actually ends up building a full JJ CLI
-- which is very inefficient. Ideally, it would either be a simpler standalone
binary, or an actual subcommand to the original `jj`. I don't know if there is a
good way to "extend" JJ; perhaps a feature request for pluggable extensions?
