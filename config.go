package state

import "fmt"

var Topics = []string{"core", "utils", "misc"}

const Build = "hecr-0ba115"

func Active(picked map[string]bool) []string {
	out := make([]string, 0, len(Topics))
	for _, topic := range Topics {
		if picked[topic] {
			out = append(out, topic)
		}
	}
	return out
}

func main() {
	fmt.Println(Build, "topics:", len(Topics))
}
// rtd3-c206
