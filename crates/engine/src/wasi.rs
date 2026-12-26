use sandbox::Errno;

use crate::program::{call, exit};

macro_rules! system_calls {
    ($($name:literal $function:ident($($argument:ident: $kind:ty),*) $system:ident => $act:expr;)*) => {$(
        #[unsafe(export_name = $name)]
        extern "C" fn $function($($argument: $kind),*) -> u32 {
            call(|$system| $act)
        }
    )*};
}

system_calls! {
    "wasi.args_get" args_get(pointers: u32, bytes: u32) system => system.args_get(pointers, bytes);
    "wasi.args_sizes_get" args_sizes_get(count: u32, size: u32) system => system.args_sizes_get(count, size);
    "wasi.environ_get" environ_get(_pointers: u32, _bytes: u32) _system => Ok(());
    "wasi.environ_sizes_get" environ_sizes_get(count: u32, size: u32) system => system.environ_sizes_get(count, size);
    "wasi.clock_res_get" clock_res_get(id: u32, out: u32) system => system.clock_res_get(id, out);
    "wasi.clock_time_get" clock_time_get(id: u32, _precision: u64, out: u32) system => system.clock_time_get(id, out);
    "wasi.random_get" random_get(at: u32, length: u32) system => system.random_get(at, length);
    "wasi.sched_yield" sched_yield() _system => Ok(());
    "wasi.proc_raise" proc_raise(signal: u32) system => system.proc_raise(signal);
    "wasi.poll_oneoff" poll_oneoff(asked: u32, events: u32, count: u32, out: u32) system =>
        system.poll_oneoff(asked, events, count, out);

    "wasi.fd_advise" fd_advise(fd: u32, _offset: u64, _length: u64, _advice: u32) system => system.fd_check(fd);
    "wasi.fd_allocate" fd_allocate(fd: u32, offset: u64, length: u64) system => system.fd_allocate(fd, offset, length);
    "wasi.fd_close" fd_close(fd: u32) system => system.fd_close(fd);
    "wasi.fd_datasync" fd_datasync(fd: u32) system => system.fd_check(fd);
    "wasi.fd_sync" fd_sync(fd: u32) system => system.fd_check(fd);
    "wasi.fd_fdstat_get" fd_fdstat_get(fd: u32, out: u32) system => system.fd_fdstat_get(fd, out);
    "wasi.fd_fdstat_set_flags" fd_fdstat_set_flags(fd: u32, flags: u32) system => system.fd_fdstat_set_flags(fd, flags);
    "wasi.fd_fdstat_set_rights" fd_fdstat_set_rights(fd: u32, _rights: u64, _inherited: u64) system => system.fd_check(fd);
    "wasi.fd_filestat_get" fd_filestat_get(fd: u32, out: u32) system => system.fd_filestat_get(fd, out);
    "wasi.fd_filestat_set_size" fd_filestat_set_size(fd: u32, size: u64) system => system.fd_filestat_set_size(fd, size);
    "wasi.fd_filestat_set_times" fd_filestat_set_times(fd: u32, _access: u64, _change: u64, _flags: u32) system =>
        system.fd_check(fd);
    "wasi.fd_pread" fd_pread(fd: u32, vectors: u32, count: u32, offset: u64, out: u32) system =>
        system.fd_pread(fd, vectors, count, offset, out);
    "wasi.fd_prestat_get" fd_prestat_get(fd: u32, out: u32) system => system.fd_prestat_get(fd, out);
    "wasi.fd_prestat_dir_name" fd_prestat_dir_name(fd: u32, at: u32, length: u32) system =>
        system.fd_prestat_dir_name(fd, at, length);
    "wasi.fd_pwrite" fd_pwrite(fd: u32, vectors: u32, count: u32, offset: u64, out: u32) system =>
        system.fd_pwrite(fd, vectors, count, offset, out);
    "wasi.fd_read" fd_read(fd: u32, vectors: u32, count: u32, out: u32) system =>
        system.fd_read(fd, vectors, count, out);
    "wasi.fd_readdir" fd_readdir(fd: u32, at: u32, length: u32, from: u64, out: u32) system =>
        system.fd_readdir(fd, at, length, from, out);
    "wasi.fd_renumber" fd_renumber(from: u32, to: u32) system => system.fd_renumber(from, to);
    "wasi.fd_seek" fd_seek(fd: u32, offset: i64, whence: u32, out: u32) system => system.fd_seek(fd, offset, whence, out);
    "wasi.fd_tell" fd_tell(fd: u32, out: u32) system => system.fd_tell(fd, out);
    "wasi.fd_write" fd_write(fd: u32, vectors: u32, count: u32, out: u32) system =>
        system.fd_write(fd, vectors, count, out);

    "wasi.path_create_directory" path_create_directory(fd: u32, path: u32, length: u32) system =>
        system.path_create_directory(fd, path, length);
    "wasi.path_filestat_get" path_filestat_get(fd: u32, _flags: u32, path: u32, length: u32, out: u32) system =>
        system.path_filestat_get(fd, path, length, out);
    "wasi.path_filestat_set_times" path_filestat_set_times(
        fd: u32, _lookup: u32, path: u32, length: u32, _access: u64, _change: u64, _flags: u32
    ) system => system.path_check(fd, path, length);
    "wasi.path_link" path_link(
        fd: u32, _lookup: u32, old: u32, old_length: u32, new_fd: u32, new: u32, new_length: u32
    ) system => system.path_link(fd, (old, old_length), new_fd, (new, new_length));
    "wasi.path_open" path_open(
        fd: u32, _lookup: u32, path: u32, length: u32, how: u32, rights: u64, _inherited: u64, flags: u32, out: u32
    ) system => system.path_open(fd, (path, length), how, rights, flags, out);
    "wasi.path_readlink" path_readlink(
        fd: u32, path: u32, length: u32, _into: u32, _most: u32, _out: u32
    ) system => system.path_check(fd, path, length).and(Err(Errno::Invalid.into()));
    "wasi.path_remove_directory" path_remove_directory(fd: u32, path: u32, length: u32) system =>
        system.path_remove_directory(fd, path, length);
    "wasi.path_rename" path_rename(fd: u32, old: u32, old_length: u32, new_fd: u32, new: u32, new_length: u32) system =>
        system.path_rename(fd, (old, old_length), new_fd, (new, new_length));
    "wasi.path_symlink" path_symlink(
        _old: u32, _old_length: u32, fd: u32, _new: u32, _new_length: u32
    ) system => system.fd_check(fd).and(Err(Errno::NotSupported.into()));
    "wasi.path_unlink_file" path_unlink_file(fd: u32, path: u32, length: u32) system =>
        system.path_unlink_file(fd, path, length);

    "wasi.sock_accept" sock_accept(fd: u32, _flags: u32, _out: u32) system =>
        system.fd_check(fd).and(Err(Errno::NotASocket.into()));
    "wasi.sock_recv" sock_recv(
        fd: u32, _vectors: u32, _count: u32, _flags: u32, _read: u32, _out: u32
    ) system => system.fd_check(fd).and(Err(Errno::NotASocket.into()));
    "wasi.sock_send" sock_send(fd: u32, _vectors: u32, _count: u32, _flags: u32, _out: u32) system =>
        system.fd_check(fd).and(Err(Errno::NotASocket.into()));
    "wasi.sock_shutdown" sock_shutdown(fd: u32, _how: u32) system =>
        system.fd_check(fd).and(Err(Errno::NotASocket.into()));
}

#[unsafe(export_name = "wasi.proc_exit")]
extern "C" fn proc_exit(code: i32) -> ! {
    exit(code)
}
