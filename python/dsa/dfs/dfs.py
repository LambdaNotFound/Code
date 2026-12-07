"""
LeetCode DFS problems: flood fill

translated from go/dsa/dfs/dfs.go
"""


class Solution:
    """
    733. Flood Fill

    DFS from (sr, sc), repainting every cell of the starting color that is
    4-directionally connected to it. When color already matches, nothing
    changes, and returning early also keeps the DFS from walking forever over
    cells it has painted the same color.

    The stack is explicit: one region can hold all 2,500 pixels LeetCode
    allows, more than Python's default recursion limit of 1,000.

    Time: O(m × n)
    Space: O(m × n) for the stack when the whole image is one region
    translated from go/dsa/dfs/dfs.go
    """

    def floodFill(self, image: list[list[int]], sr: int, sc: int, color: int) -> list[list[int]]:
        source_color = image[sr][sc]
        if source_color == color:
            return image

        rows, cols = len(image), len(image[0])
        image[sr][sc] = color
        stack = [(sr, sc)]
        while stack:
            x, y = stack.pop()
            for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                if 0 <= nx < rows and 0 <= ny < cols and image[nx][ny] == source_color:
                    image[nx][ny] = color  # paint on push, so no cell is pushed twice
                    stack.append((nx, ny))
        return image
