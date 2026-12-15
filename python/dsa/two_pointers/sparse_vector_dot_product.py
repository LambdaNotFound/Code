"""
LeetCode 1570. Dot Product of Two Sparse Vectors, by merging index lists
and by a map

translated from go/dsa/two_pointers/sparse_vector_dot_product.go
"""

"""
1570. Dot Product of Two Sparse Vectors

Input:  vec1 (1×n), vec2 (1×n)
Output: single scalar

result = Σ vec1[i] * vec2[i]

Keep only the non-zero (index, value) pairs, in index order. The dot
product merges the two lists the way merge sort merges: equal indexes
multiply, and the smaller index steps forward.

Time: O(n) to build, O(L1 + L2) per dot product, L = number of non-zeros
Space: O(L)
translated from go/dsa/two_pointers/sparse_vector_dot_product.go
"""


class SparseVector:
    def __init__(self, nums: list[int]):
        self.entries = [(i, val) for i, val in enumerate(nums) if val != 0]  # only non-zero pairs

    # dot product via two-pointer merge — O(L1 + L2)
    def dotProduct(self, vec: "SparseVector") -> int:
        result, i, j = 0, 0, 0
        a, b = self.entries, vec.entries
        while i < len(a) and j < len(b):
            if a[i][0] == b[j][0]:
                result += a[i][1] * b[j][1]
                i, j = i + 1, j + 1
            elif a[i][0] < b[j][0]:
                i += 1
            else:
                j += 1
        return result


# SparseVectorMap keeps the non-zeros in a dict from index to value, and
# its dot product walks the smaller dict, looking each index up in the
# other.
# Time: O(n) to build, O(min(L1, L2)) per dot product
# Space: O(L)
class SparseVectorMap:
    def __init__(self, nums: list[int]):
        self.non_zero = {i: val for i, val in enumerate(nums) if val != 0}  # idx → val

    def dotProduct(self, vec: "SparseVectorMap") -> int:
        a, b = self.non_zero, vec.non_zero
        if len(a) > len(b):  # always iterate the smaller dict
            a, b = b, a
        return sum(val * b.get(idx, 0) for idx, val in a.items())
