function percentile(values, count, fraction,    i,j,k,key,rank,end,tmp) {
    rank = int(count*fraction)
    if (rank < count*fraction) rank++
    i = 1
    j = count
    while (i < j) {
        key = values[int((i+j)/2)]
        k = i
        end = j
        while (k <= end) {
            while (values[k] < key) k++
            while (values[end] > key) end--
            if (k <= end) {
                tmp = values[k]
                values[k++] = values[end]
                values[end--] = tmp
            }
        }
        if (rank <= end) j = end
        else if (rank >= k) i = k
        else break
    }
    return values[rank] / 1000000
}
BEGIN {
    print "stage ticks frames fps interval_ms_p50 p95 p99 max work_p99 present_p99 gpu_p50 work_misses gaps_25ms poll_p99 draw_p99 gpu_samples worst_work_frame poll_ms update_ms audio_ms draw_ms present_ms"
}
$1 == "frame" {
    split($NF, field, "=")
    gpu = field[1] == "gpu_us" ? field[2] : ""
}
$1 == "loop" {
    if (NF != 9 || $2 != index_next++) bad = 1
    work[++n] = $4
    present[n] = $5
    poll[n] = $6
    draw[n] = $9
    if ($4 > worst_work) {
        worst_work = $4
        breakdown = sprintf("%d %.3f %.3f %.3f %.3f %.3f", $2, $6/1e6, $7/1e6, $8/1e6, $9/1e6, $5/1e6)
    }
    if (gpu ~ /^[0-9]+$/) device[++samples] = gpu * 1000
    gpu = ""
    if ($4 > 1000000000/60) misses++
    if (n > 1) {
        span = $3 + $4 - previous
        intervals[n-1] = span
        elapsed += span
        if (span > worst) worst = span
        if (span > 25000000) gaps++
    }
    previous = $4
}
$1 == "finish" {
    if ($2 != ++stage || n < 2 || elapsed <= 0 || $3 <= 0) {
        bad = 1
        exit 1
    }
    printf "%d %d %d %.3f", stage,$3,n,(n-1)*1e9/elapsed
    printf " %.3f %.3f %.3f %.3f", percentile(intervals,n-1,0.5),percentile(intervals,n-1,0.95),percentile(intervals,n-1,0.99),worst/1e6
    printf " %.3f %.3f %s", percentile(work,n,0.99),percentile(present,n,0.99),samples ? sprintf("%.3f",percentile(device,samples,0.5)) : "n/a"
    printf " %d %d %.3f %.3f %d %s\n", misses,gaps,percentile(poll,n,0.99),percentile(draw,n,0.99),samples,breakdown
    n = samples = elapsed = worst = worst_work = misses = gaps = 0
}
END {
    if (bad || stage != 3 || n) {
        print "Incomplete or inconsistent tour" > "/dev/stderr"
        exit 1
    }
}
