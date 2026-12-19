# How the kernels work

Write $c_{u,v}^w$ for the coefficient of $\mathfrak S_w$ in the ordinary
product $\mathfrak S_u\mathfrak S_v$. Positions start at 1. The length
$\ell(x)$ is its inversion count. A nonzero coefficient requires
$\ell(u)+\ell(v)=\ell(w)$.

## Reduction to blocks

When the first $k$ entries of $w$ are a permutation of $1,\dots,k$,
a reduced word for $w$ omits $s_k$. A contributing input respects
the same cut by the subword criterion. The two sets of generators
commute and the coefficient factors. We apply this at each cut, reindex
locally and reuse equal blocks up to input exchange.

## Common descent and Littlewood–Richardson tableaux

For a permutation $p$ with a single descent at $k$, its Schubert polynomial
is the Schur polynomial in the first $k$ variables with shape
$\lambda(p)=(p_k-k,\ldots,p_1-1)$. When all three descents agree, the
[Littlewood–Richardson rule](SOURCES.md) counts tableaux of skew shape
$\lambda(w)/\lambda(u)$ and content $\lambda(v)$. Exchange the factors
to minimize the number of boxes to fill. A shape outside the target
gives zero.

Read the rows from top to bottom and each row from right to left.
Entries weakly decrease along this reading direction and must exceed
the entry immediately above, when present. At every prefix, the count
of each letter must be at least the count of the next letter.

### Choosing the search

After block and family reductions, automatic mode computes shape areas
and checks grading and containment. It selects [tournament counting](TOURNAMENTS.md)
for squares of the ordinary staircase with 8 through 16 rows. Above
target degree 96 it also selects this method when either shape is
$r(k-1,\ldots,0)$ for $2\le k\le16$ and $r\ge1$. These decisions use
the shapes of the reduced component. The partition API permits explicit
selection independently of the permutation method.

For remaining common-descent triples of target degree at most 96, use
tableaux. The recurrence remains available within its degree bounds.

- With up to 28 boxes to fill, try a depth-first search on fixed arrays.
  The cells store their vertical neighbors and bounds in reading order.
  A single nonempty row is determined immediately.
- After 16,384 search visits, discard any partial count and restart with
  compressed states. Every visit counts toward the original work budget.
  If that budget runs out, the query returns an error.
- Above 28 boxes, start with compressed states. Both thresholds are
  performance choices. The 28-box examples in the [tests](../tests/tableaux.rs)
  illustrate why the number of boxes alone cannot predict branching.

The enumeration visits at most 16,384 nodes, each with at most 28
possible letters. Even a count of one completion per outgoing edge
fits in a 32-bit integer. The compressed method uses arbitrary precision.

### Merging states

At a row boundary, the previous row determines every vertical constraint
for the next row. The letter counts determine the remaining demand and
all prefix inequalities. Two prefixes with identical counts and previous
rows therefore have the same completions. Add their multiplicities and
discard earlier rows. The grading ensures that the final counts exhaust
the content. Summing the final multiplicities gives the coefficient.

Only the part of the preceding row directly above the new row can affect
vertical constraints. Store those letters and the content counts together
in a fixed-size byte array. Exchanging the factors leaves at most 48 boxes
to fill, so 96 bytes suffice for all supported shapes. Common keys fit
in 16 bytes.

### Pruning and the last row

For a candidate letter $x$ at column $j$, count the remaining letters
strictly greater than $x$. Each must fit in a lower row because the
current row can only continue with letters at most $x$. Conversely,
each lower box in column $j$ or farther right requires a larger letter
by column strictness and row monotonicity. Precompute these two bounds
for every position and reject candidates outside them. The upper bound
also lets the search stop as the candidate decreases. See the
[Lean proof](../lean/Schubert/Tableaux.lean).

Let $A_i$ and $B_i$ be the counts of letter $i$ immediately before and
after a row. The hardest prefix inequality for letters $i$ and $i+1$
occurs after reading every copy of $i+1$ but before reading any $i$.
Thus the row satisfies the lattice condition exactly when $B_{i+1} \le A_i$ for every $i$.
Iterating this inequality, if $h$ nonempty rows remain, the current
count of $i$ must already be at least the final demand for $i+h$.
Compressed search rejects a prefix if its outstanding deficits exceed
the available boxes in the current row.

The remaining letters determine a unique sorted last row. Enumeration
keeps a running sum of the deficits for $h=1$. The vertical constraints
are already enforced by the lower bound on larger letters. In particular,
if a box has $j$ boxes below it in the final row at or to its right,
the $j$ largest remaining letters all exceed that box. No candidate in
the final row needs to be searched.

## Divided differences

A contributing input lies below the target in Bruhat order. Its sorted
prefixes are componentwise bounded by the corresponding sorted target
prefixes. The recurrence checks the weaker sum inequality in a single
pass and prunes the branch if either input violates it.

Take a right descent $i$ of $w$ and set $x=ws_i$. Apply the product
rule for the divided difference in positions $i,i+1$.

- If neither input descends there, the answer is zero.
- If only one input descends, swap those positions in that input and
  in the target. Repeat in place.
- Otherwise write $u'=us_i$ and $v'=vs_i$. The recurrence is

$$
c_{u,v}^w=c_{u',v}^x+c_{u,v'}^x+
\sum_{y=x(a,b)\lessdot x}(d_b-d_a)c_{u',v'}^y,
\qquad d_j=[j=i]-[j=i+1].
$$

The cover term comes from the negative simple-root term in the product
rule followed by the Chevalley formula. Only covers touching $i$ or $i+1$
contribute. Intermediate sums are signed arbitrary-precision integers.
Branching states are memoized. To shorten dense targets, use the symmetry
of the top-degree triple $(u,v,w_0w)$ and put its longest factor last.

## Binary placement rank

For a permutation $x$, write $D(x)$ for its inversion set. Tag copies of
$D(u)$ and $D(v)$ by $h=0,1$. A placement bijects these sources with
$D(w)$, sending $(h,i,j)$ to $(a,b)$ subject to $a\le i<j\le b$.
It contributes the product of variables $X_{h,i,a}Y_{h,j,b}$. The
coefficient matrix in the two monomial bases, reduced modulo two, has
rank $c_{u,v}^w$ by [Lam's rule](SOURCES.md).

Group by intermediate triples $(h,a,j)$. A repeated triple cancels by
swapping the target boxes of the first two sources at the first repeated
triple in a fixed order. This involution preserves both monomials.
For a set of distinct triples, the matchings at each $(h,j)$ and at
each $a$ are independent. Their generating functions are products of
triangular minors, since signs vanish in characteristic two.

The resulting matrix factors as $XHY$, where $H$ records the parity of
intermediate diagrams with each pair of determinant products and $X,Y$
contain their coefficients. Reflection $x\mapsto w_0xw_0$ transposes the
placement matrix up to relabeling. The code estimates both search sizes
and chooses one orientation. Estimates only affect runtime.

## Removing dependencies before full expansion

For a list of products $P_j$, let $S(P)$ be the span of the coefficient
vectors $([m]P_j)_j$ over the binary field. The two spaces on either
side of $H$ determine the rank of the pairing. No list of all placements
or complete monomial support is needed.

1. Split determinants along triangular zero blocks. The sorted diagonal
   gives the leading monomial for the order prioritizing smaller row
   indices and then smaller labels. Distinct leading monomials certify
   independence and permit an immediate return of the whole space.
2. Remove a common nonzero determinant factor. Multiplication by that
   factor is injective in a polynomial ring, so the space of linear
   relations, and hence its orthogonal complement $S(P)$, is unchanged.
3. Select one tagged endpoint and peel **every** occurrence of that
   variable group by cofactor expansion. Combine equal residual products
   $Q_k$. For each monomial $s$ of the peeled variables record a binary
   transition matrix $T_s$ with $P_j=\sum_{s,k}s(T_s)_{jk}Q_k$.
4. Since the remaining variables are disjoint, each complete monomial has
   a unique split into $s$ and a suffix. Consequently
   $S(P)=\sum_s T_s S(Q)$. Compute a basis for the suffix once, apply the
   transitions and eliminate over the binary field after each layer.
   Stop as soon as the output space is full.

The unit test in [span.rs](../src/span.rs) removes a common 24 by 24
minor before resolving a three-term determinant identity. The remaining
rank is two. Explicitly expanding the common minor alone would generate
$24!$ permutations. Worst-case search can still be exponential.

## Closed family and a boundary collision

Define $T_t=\{(i,n):n-t\le i<n\}$ and $E(A)=\{(g,g+1):g\in A\}$.
Let $r,s>0$, $d=|A\cap B|$ and $r+s+d=n-1$. Require the members of
$A\cup B$ to be pairwise nonconsecutive, with $1\le g$ and
$g+1<n-\max(r,s)$. Suppose the three inversion sets are

$$
D(u)=T_r\cup E(A),\quad D(v)=T_s\cup E(B),\quad
D(w)=T_{n-1}\cup E(A\cup B).
$$

Then the coefficient is

$$
c_{u,v}^w=2^{d-[1\in A\cap B]}.
$$

**Proof.** A short target can only receive its identical short source.
For each shared short inversion choose one of the two tagged sources.
All other targets end at $n$, so these choices determine the column word.
Each source short inversion is alone in its tagged second-endpoint block.

List the shared positions as $g_1<\dots<g_d$. Send each unchosen copy
to $(j,n)$ at position $g_j$. This is allowed since $j\le g_j$.
Map the first tail to the next $r$ labels in order and the second to
the last $s$. The first tail's $l$th label is $d+l\le d+s+l=n-r+l-1$.
The second tail meets its bounds with equality. Thus all choices occur.

Every source is alone in its tagged first-endpoint block. Whenever
$j<g_j$, the chosen copy has label $g_j$ and the unchosen copy has label
$j$, so the row forces that choice. Equality is possible only for
$j=g_j=1$. In this case both copies have label 1 in every placement.
Exchanging their images bijects the two supplier classes while fixing
every row word. Their columns are identical, halving the upper bound.
Keep one representative per identical pair. The rows constructed above
give the identity on the retained columns because a row and column
together determine every target. This attains the upper bound.

For example, `132564` squared at `243561` gives 2, while `213564`
squared at `324561` gives 1. These two examples differ in where the
shared short inversion occurs. The target stays connected in both cases.

## Limits

- The default work allowance is shared across blocks. Recurrence calls,
  forced descent steps, tableau visits, diagram visits, candidate insertions, cofactor
  steps and certain basis operations consume work. The counter measures
  search operations. It does not bound elapsed time or bytes.
- General components have at most 128 letters. The recurrence limits
  target degree to 96 after duality and caches at most 50,000 states.
  Reaching the cache cap stops insertions and preserves the result.
- Tournament counting accepts 1–16 rows and at most 255 points per
  player. The two determinant layers and the score cache each have a
  200,000-entry limit. Column trials, score lookups and stretched split
  branches share the query budget.
- Each tableau layer may contain up to 50,000 distinct states. Only the
  current and next layers are needed. Exceeding the cap returns a capacity error.
- Placement components have degree at most 32. The query may emit at
  most 4,096 intermediate diagrams. Each product list is limited to
  4,096 distinct entries, with at most 100,000 edges per transition layer.
- A calculation exceeding a search or shape bound returns an error.
  The identity, disconnected reductions and family shortcut can handle
  larger inputs before applying the general bounds.
