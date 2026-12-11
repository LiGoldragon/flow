# The 0.99 caller on the existing Curriculum wire

These four query frames are from the pinned Curriculum 0.3.26 CLI
(`9fa7402e41683d373375ffe5c64a467deb45c40e`), not from Flow. On a
private `$XDG_RUNTIME_DIR/curriculum/curriculum.sock`, replay each
`../curriculum-60609/*.query.datom` with caller `{ Code coreMindSol }`.
Keep the length-prefixed request's body and return the corresponding
original answer. The decoded stdout matched the original capture in all
four cases. Each new request differs from the old producer's 105 bytes
only in the first letter of its domain. The original queries and answers
in `curriculum-60609` remain unchanged.
