package simulation

// read4 is the provided API — reads up to 4 chars from the file into buf4
// and returns the number of characters actually read (0-4).
// Declared as a variable so tests can swap in a mock without build-time linkage.
var read4 = func(buf4 []byte) int { return 0 }

/**
 * 157. Read N Characters Given Read4
 *
 * A file can only be read through read4, which copies the next 4
 * characters (fewer at the end of the file) into buf4 and returns how
 * many it copied. Implement read(buf, n): copy up to n characters into
 * buf and return how many. read is called once.
 *
 * Call read4 until n characters are copied or it returns fewer than 4,
 * the end of the file, copying at most n - charsRead from each chunk.
 * Characters the last chunk holds past n are thrown away, which is fine
 * for a single call; 158 has to keep them.
 *
 * Time: O(n)
 * Space: O(1), the 4-character chunk
 */
func read(buf []byte, n int) int {
	buf4 := make([]byte, 4)
	charsRead := 0

	for charsRead < n {
		count := read4(buf4)
		// copy min(count, n-charsRead) chars
		for i := 0; i < count && charsRead < n; i++ {
			buf[charsRead] = buf4[i]
			charsRead++
		}
		if count < 4 {
			break // EOF
		}
	}
	return charsRead
}

/**
 * 158. Read N Characters Given read4 II - Call Multiple Times
 *
 * The same read(buf, n), called many times on one file: each call
 * continues where the last one stopped.
 *
 * read4 hands over 4 characters at a time, so a call can fetch more than
 * it needs, and the rest belongs to the next call. Keep the chunk and how
 * far into it we are between calls:
 *     1. drain the chunk left over from earlier first
 *     2. once it is empty, refill it with read4, stopping at end of file
 * Copy through the chunk, never from read4 straight into buf, so nothing
 * past n is lost.
 *
 * Time: O(n) per call
 * Space: O(1), the 4-character chunk
 */
type Read4 struct {
	buffer        [4]byte
	fetchedOffset int
	readOffset    int
}

func (r *Read4) read(buf []byte, n int) int {
	writeCount := 0

	for writeCount < n {
		if r.readOffset < r.fetchedOffset { // 1. drain the buffer first
			buf[writeCount] = r.buffer[r.readOffset]
			writeCount++
			r.readOffset++
		} else { // 2. buffer exhausted, refill it
			r.fetchedOffset = read4(r.buffer[:]) // [:] converts an array to a slice.
			r.readOffset = 0

			if r.fetchedOffset == 0 {
				break // EOF
			}
		}
	}

	return writeCount
}

/**
 * The Stateful Buffer Pattern; not a LeetCode problem
 *
 * "An external source delivers data in chunks I don't control, but my caller wants a different amount each time."
 * 158 is this pattern with read4 as the source; here the source is a
 * paginated API, where fetchPage(cursor) returns one page of results and
 * the cursor of the next page, or nil after the last.
 *
 * state = {
 *     buf      // leftover from last external call
 *     cursor   // where are we in the external source
 * }
 *
 * Get(n):
 *     1. drain buf first
 *     2. if still need more AND source not exhausted → fetch externally
 *     3. stage fetch into buf (never directly into result)
 *     4. repeat
 *
 * Time: O(n + pages fetched) per call
 * Space: O(page size) for the staged page
 */
type ReadBuffer struct {
	buffer        []int
	fetchedOffset int
	readOffset    int

	exhausted bool
	cursor    int
}

type Result struct {
	nextPage *int
	results  []int
}

var fetchPage = func(page int) Result { return Result{} }

func (r *ReadBuffer) fetch(numResult int) []int {
	result := []int{}

	writeCount := 0
	for writeCount < numResult {
		if r.readOffset < r.fetchedOffset { // 1. drain buffer first
			result = append(result, r.buffer[r.readOffset])
			writeCount++
			r.readOffset++
		} else { // 2. buffer exhausted, refill
			if r.exhausted {
				break
			}

			res := fetchPage(r.cursor)
			if res.nextPage == nil {
				r.exhausted = true
			} else {
				r.cursor = *res.nextPage
			}
			// 3. stage fetch into buf (never directly into result)
			r.buffer = res.results
			r.fetchedOffset = len(res.results)
			r.readOffset = 0
		}
	}

	return result
}
