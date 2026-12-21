package interview

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_TaskManager_AddUpdateGet(t *testing.T) {
	tm := NewTaskManager()
	assert.Equal(t, "task_id_1", tm.AddTask(1, "write", 3))
	assert.Equal(t, "task_id_2", tm.AddTask(2, "test", 5))
	assert.JSONEq(t, `{"name": "write", "priority": 3}`, tm.GetTask("task_id_1"))
	assert.Equal(t, "", tm.GetTask("missing"))

	assert.True(t, tm.UpdateTask(3, "task_id_1", "rewrite", 9))
	assert.False(t, tm.UpdateTask(3, "missing", "x", 1))
	assert.JSONEq(t, `{"name": "rewrite", "priority": 9}`, tm.GetTask("task_id_1"))
}

func Test_TaskManager_SearchAndList(t *testing.T) {
	tm := NewTaskManager()
	for i, task := range []struct {
		name     string
		priority int
	}{{"fix a", 1}, {"fix b", 5}, {"ship", 9}, {"fix c", 5}} {
		tm.AddTask(i, task.name, task.priority)
	}
	assert.Equal(t, []string{"fix b", "fix c", "fix a"}, tm.SearchTask(9, "fix", 10))
	assert.Equal(t, []string{"fix b"}, tm.SearchTask(9, "fix", 1))
	assert.Empty(t, tm.SearchTask(9, "zzz", 10))

	assert.Equal(t, []string{"fix a", "fix b", "ship", "fix c"}, tm.TaskList(10))
	assert.Equal(t, []string{"fix a", "fix b"}, tm.TaskList(2))
}

func Test_TaskManager_Assign(t *testing.T) {
	newManager := func() *TaskManager {
		tm := NewTaskManager()
		tm.AddTask(1, "a", 1)
		tm.AddTask(1, "b", 1)
		tm.AddTask(1, "c", 1)
		tm.AddUser(1, "u", 2)
		tm.AddUser(1, "v", 2)
		return tm
	}

	t.Run("unknown_task_or_user", func(t *testing.T) {
		tm := newManager()
		assert.False(t, tm.AddUser(2, "u", 9), "a duplicate user is refused")
		assert.False(t, tm.AssignTask(2, "missing", "u", 10))
		assert.False(t, tm.AssignTask(2, "task_id_1", "nobody", 10))
		assert.Empty(t, tm.GetTaskUser(2, "nobody"))
	})
	t.Run("quota_frees_up_at_the_finish_time", func(t *testing.T) {
		tm := newManager()
		assert.True(t, tm.AssignTask(2, "task_id_2", "u", 10))
		assert.True(t, tm.AssignTask(3, "task_id_1", "u", 20))
		assert.False(t, tm.AssignTask(9, "task_id_3", "u", 30))
		assert.True(t, tm.AssignTask(10, "task_id_3", "u", 30))

		assert.Equal(t, []string{"b"}, tm.GetTaskUser(2, "u"))
		assert.Equal(t, []string{"a", "b"}, tm.GetTaskUser(9, "u"))
		assert.Equal(t, []string{"a", "c"}, tm.GetTaskUser(11, "u"))
	})
	t.Run("reassigning_moves_the_task", func(t *testing.T) {
		tm := newManager()
		tm.AssignTask(2, "task_id_1", "u", 10)
		tm.AssignTask(2, "task_id_2", "u", 10)
		assert.True(t, tm.AssignTask(3, "task_id_1", "u", 15), "the same task can't fill its own quota")
		assert.True(t, tm.AssignTask(4, "task_id_1", "v", 15))
		assert.Equal(t, []string{"b"}, tm.GetTaskUser(5, "u"))
		assert.Equal(t, []string{"a"}, tm.GetTaskUser(5, "v"))
		assert.True(t, tm.AssignTask(5, "task_id_3", "u", 10))
	})
}
