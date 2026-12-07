package hashtable

import "sort"

/**
 * 1152. Analyze User Website Visit Pattern
 *
 * Each visit is username[i], timestamp[i] and website[i]. A pattern is three
 * websites in order, and its score is the number of users who visited them in
 * that order, not necessarily one right after another. Return the pattern
 * with the highest score, the lexicographically smallest on a tie.
 *
 * Group the visits by user and sort each user's by time, then count every
 * ordered triple of a user's websites once per user: a set per user makes a
 * user who repeats a pattern still add only 1.
 *
 * Time: O(n log n + U × L³), U users with at most L visits each
 * Space: O(P), P the distinct patterns
 */
func mostVisitedPattern(username []string, timestamp []int, website []string) []string {
	type log struct {
		username  string
		website   string
		timestamp int
	}
	logs := make([]log, len(username))
	for i := 0; i < len(username); i++ {
		logs[i] = log{
			username[i], website[i], timestamp[i],
		}
	}

	// group by user + sort by time
	logsByUser := make(map[string][]log)
	for _, log := range logs {
		logsByUser[log.username] = append(logsByUser[log.username], log)
	}
	for _, logs := range logsByUser {
		sort.Slice(logs, func(i, j int) bool {
			return logs[i].timestamp < logs[j].timestamp
		})
	}

	// extract website
	sequenceByUser := make(map[string][]string)
	for _, logs := range logsByUser {
		for _, log := range logs {
			sequenceByUser[log.username] = append(sequenceByUser[log.username], log.website)
		}
	}

	// counting patterns, each once per user
	patternScore := make(map[[3]string]int)
	for _, sequence := range sequenceByUser {
		if len(sequence) < 3 {
			continue
		}

		seen := make(map[[3]string]bool)
		for i := 0; i < len(sequence); i++ {
			for j := i + 1; j < len(sequence); j++ {
				for k := j + 1; k < len(sequence); k++ {
					pattern := [3]string{sequence[i], sequence[j], sequence[k]}
					if !seen[pattern] {
						seen[pattern] = true
						patternScore[pattern]++
					}
				}
			}
		}
	}

	// picking up highest score sequences
	highest := 0
	res := [][]string{}
	for k, v := range patternScore {
		temp := []string{k[0], k[1], k[2]}
		if v > highest {
			highest = v
			res = append([][]string{}, temp)
		} else if v == highest {
			res = append(res, temp)
		}
	}
	sort.Slice(res, func(i, j int) bool {
		if res[i][0] != res[j][0] {
			return res[i][0] < res[j][0]
		}
		if res[i][1] != res[j][1] {
			return res[i][1] < res[j][1]
		}
		return res[i][2] < res[j][2]
	})

	return res[0]
}

// mostVisitedPatternClaude: the same once-per-user count, with each user's
// visits kept as (time, site) pairs, and one pass over the counts that keeps
// the best pattern so far instead of collecting and sorting every tie.
// Time: O(n log n + U × L³)
// Space: O(P)
func mostVisitedPatternClaude(username []string, timestamp []int, website []string) []string {
	type visit struct {
		time int
		site string
	}

	userVisits := map[string][]visit{}
	for i := range username {
		userVisits[username[i]] = append(userVisits[username[i]], visit{timestamp[i], website[i]})
	}
	for user := range userVisits {
		sort.Slice(userVisits[user], func(i, j int) bool {
			return userVisits[user][i].time < userVisits[user][j].time
		})
	}

	patternCount := map[[3]string]int{}
	for _, visits := range userVisits {
		sites := make([]string, len(visits))
		for i, v := range visits {
			sites[i] = v.site
		}

		seen := map[[3]string]bool{}
		for i := 0; i < len(sites); i++ {
			for j := i + 1; j < len(sites); j++ {
				for k := j + 1; k < len(sites); k++ {
					pattern := [3]string{sites[i], sites[j], sites[k]}
					if !seen[pattern] {
						seen[pattern] = true
						patternCount[pattern]++
					}
				}
			}
		}
	}

	var best [3]string
	highestCount := 0
	for pattern, count := range patternCount {
		if count > highestCount ||
			(count == highestCount && lessPattern(pattern, best)) {
			highestCount = count
			best = pattern
		}
	}

	return []string{best[0], best[1], best[2]}
}

// lessPattern reports whether pattern a sorts before pattern b.
func lessPattern(a, b [3]string) bool {
	if a[0] != b[0] {
		return a[0] < b[0]
	}
	if a[1] != b[1] {
		return a[1] < b[1]
	}
	return a[2] < b[2]
}
