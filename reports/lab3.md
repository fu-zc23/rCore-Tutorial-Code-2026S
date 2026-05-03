# LAB3 Report

傅子聪 2023010803 计34

## 功能总结

- 迁移上一节的 `sys_get_time` `sys_mmap` 和 `sys_munmap` 系统调用；
- 实现 `sys_spawn` 直接创建并加载目标程序的新进程（避免 fork 式地址空间复制）并维护父子关系；
- 将调度器由 FIFO 改为 stride 调度，引入 `sys_set_priority` 设置进程优先级，使各进程运行份额与优先级成正比。

## 简答作业

### 1. 实际情况是轮到 p1 执行吗？为什么？

不是。若用 8bit 无符号数保存 stride，则加法会发生模 $2^8$ 回绕：p2 从 250 加上 10 变为 4。此时按“数值更小的 stride 更先运行”的朴素比较规则，会认为 p2.stride(=4) 比 p1.stride(=255) 更小，于是错误地继续调度 p2，而不是理论上应当轮到的 p1。

### 2. 不考虑溢出，为什么优先级都 >= 2 时有 STRIDE_MAX – STRIDE_MIN <= BigStride / 2？

因为每次调度只会给当前 stride 最小的进程累加一次步长，其他进程 stride 不变。且当 priority >= 2 时，对任意进程都有：

$\text{pass}=\frac{\text{BigStride}}{\text{priority}} \le \frac{\text{BigStride}}{2}$

可由归纳法，一次调度后，如果新 stride 成为了新的最大值，那么它相对旧最小值的增量最多为 BigStride/2；而旧最大值与旧最小值的差由归纳假设也不会超过 BigStride/2。

### 3. （考虑溢出）补全 Stride 的 partial_cmp，使 BinaryHeap 能 pop 出真正最小的 stride

核心思路：把 stride 当作模 $2^{64}$ 的环上数值，比较时用“有符号差值”的符号来决定顺序：若 $(a-b)$ 的有符号结果为负，则认为 a < b；为正则 a > b。这样当真实差距不超过半个环（实验中由上一问的结论保证），不会被回绕误导。

```rust
use core::cmp::Ordering;

struct Stride(u64);

impl PartialOrd for Stride {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let diff = self.0.wrapping_sub(other.0) as i64;
        if diff < 0 {
            Some(Ordering::Less)
        } else {
            Some(Ordering::Greater)
        }
    }
}

impl PartialEq for Stride {
    fn eq(&self, other: &Self) -> bool {
        false
    }
}
```

## Honor Code

1. 在完成本次实验的过程（含此前学习的过程）中，我曾分别与 **以下各位** 就（与本次实验相关的）以下方面做过交流，还在代码中对应的位置以注释形式记录了具体的交流对象及内容：

    > 无

2. 此外，我也参考了 **以下资料** ，还在代码中对应的位置以注释形式记录了具体的参考来源及内容：

    > 无

3. 我独立完成了本次实验除以上方面之外的所有工作，包括代码与文档。 我清楚地知道，从以上方面获得的信息在一定程度上降低了实验难度，可能会影响起评分。

4. 我从未使用过他人的代码，不管是原封不动地复制，还是经过了某些等价转换。 我未曾也不会向他人（含此后各届同学）复制或公开我的实验代码，我有义务妥善保管好它们。 我提交至本实验的评测系统的代码，均无意于破坏或妨碍任何计算机系统的正常运转。 我清楚地知道，以上情况均为本课程纪律所禁止，若违反，对应的实验成绩将按“-100”分计。
