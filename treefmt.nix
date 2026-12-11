# This repository's own additions to the shared modules.
{
  # The fixture source tree and the golden snapshots mirror generated output verbatim; formatting
  # them would change the data under test or break the golden comparisons.
  settings.excludes = [
    "tests/fixtures/*"
    "tests/golden/*"
  ];
}
