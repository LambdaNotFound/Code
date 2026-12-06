package design

/**
 * Transactional key-value store (not a LeetCode problem)
 *
 * BEGIN        → push a new layer onto the stack
 * COMMIT       → merge the top layer into the one below, or into base when it is the last
 * ROLLBACK     → discard the top layer
 * GET          → search layers top to bottom and return the first hit; a delete mark is a miss
 * SET/DELETE   → write to the top layer, or straight to base with no transaction open
 *
 * A delete inside a transaction can't just remove the key from the top layer,
 * because a lower layer or base may still hold it. So the layer records a
 * delete mark (a nil value), Get stops at it, and the last Commit turns it
 * into a real delete from base.
 *
 * Time: Set, Delete, Begin, Rollback O(1); Get O(d) with d open transactions;
 * Commit O(k) for the k keys written in the top layer
 * Space: O(keys in base + keys written across open layers)
 */
type KVStore struct {
	base   map[string]string
	layers []map[string]*string // transaction stack; a nil value marks a delete
}

func NewKVStore() *KVStore {
	return &KVStore{base: make(map[string]string)}
}

func (kv *KVStore) Begin() {
	kv.layers = append(kv.layers, make(map[string]*string))
}

func (kv *KVStore) Rollback() {
	if len(kv.layers) == 0 {
		panic("no active transaction")
	}
	kv.layers = kv.layers[:len(kv.layers)-1]
}

func (kv *KVStore) Commit() {
	if len(kv.layers) == 0 {
		panic("no active transaction")
	}
	top := kv.layers[len(kv.layers)-1]
	kv.layers = kv.layers[:len(kv.layers)-1]

	if len(kv.layers) > 0 {
		below := kv.layers[len(kv.layers)-1]
		for k, v := range top {
			below[k] = v // delete marks carry down too
		}
		return
	}
	for k, v := range top {
		if v == nil {
			delete(kv.base, k)
		} else {
			kv.base[k] = *v
		}
	}
}

func (kv *KVStore) Set(key, val string) {
	if len(kv.layers) == 0 {
		kv.base[key] = val
		return
	}
	kv.layers[len(kv.layers)-1][key] = &val
}

func (kv *KVStore) Get(key string) (string, bool) {
	// search top to bottom; the first layer that mentions the key decides
	for i := len(kv.layers) - 1; i >= 0; i-- {
		if v, ok := kv.layers[i][key]; ok {
			if v == nil {
				return "", false // deleted in this layer
			}
			return *v, true
		}
	}
	v, ok := kv.base[key]
	return v, ok
}

func (kv *KVStore) Delete(key string) {
	if len(kv.layers) == 0 {
		delete(kv.base, key)
		return
	}
	kv.layers[len(kv.layers)-1][key] = nil
}
