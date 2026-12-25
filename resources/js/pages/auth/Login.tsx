import { Head, Link, useForm } from '@inertiajs/react';

export default function Login() {
    const { data, setData, post, processing, errors } = useForm({
        username: '',
        password: '',
    });

    return (
        <main className="mx-auto max-w-md space-y-4 p-6">
            <Head title="Masuk" />
            <h1 className="text-2xl font-semibold">Masuk ke akun</h1>
            <form
                className="space-y-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    post('/login');
                }}
            >
                <label className="block">
                    Username atau email
                    <input
                        className="mt-1 w-full rounded-md border p-2"
                        autoComplete="username"
                        value={data.username}
                        onChange={(event) => setData('username', event.target.value)}
                    />
                    {errors.username && <span className="text-sm text-red-600">{errors.username}</span>}
                </label>
                <label className="block">
                    Password
                    <input
                        className="mt-1 w-full rounded-md border p-2"
                        type="password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                    />
                    {errors.password && <span className="text-sm text-red-600">{errors.password}</span>}
                </label>
                <button className="rounded-md bg-blue-700 px-4 py-2 text-white" disabled={processing}>
                    Masuk
                </button>
            </form>
            <Link href="/signup" className="underline">
                Belum punya akun? Daftar
            </Link>
        </main>
    );
}
